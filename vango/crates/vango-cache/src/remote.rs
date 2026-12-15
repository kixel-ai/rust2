//! Remote caches a daemon fetches its misses from and uploads its commits to.

use std::{
	collections::{BTreeSet, VecDeque},
	fs::File,
	io::{self, Read, Write},
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::Duration,
};

use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Notify, Semaphore, watch},
	time::{Instant, sleep},
};

use crate::{
	ActionResult, Backend, CommitOutcome, Digest, Error, Health, InputSet, Namespace, RemoteStatus, Result, Uploads,
	model::{FRAME, INLINE},
	protocol::validate,
	store::Scope,
};

pub(crate) mod hub;
mod s3;
pub(crate) mod stream;

/// The header naming the lease a hub's hit holds.
pub(crate) const LEASE_HEADER: &str = "x-vango-lease";
/// The longest a connection attempt may take before the remote counts as unreachable.
const CONNECT: Duration = Duration::from_millis(750);
/// How long an unreachable remote is left alone before each background probe.
const BACKOFF: Duration = Duration::from_secs(30);
/// Concurrent remote restores. Uploads have their own workers, so a backlog never delays a restore.
const RESTORES: usize = 8;
/// Concurrent uploads.
pub(crate) const UPLOADERS: usize = 4;
/// Actions waiting to upload. Past this, a commit's upload is counted failed rather than queued.
const QUEUED: usize = 16 * 1024;
/// The most inline output bytes one remote action may carry, all held in memory while it imports.
const INLINE_TOTAL: u64 = 64 * 1024 * 1024;
/// The longest a throttled remote is left alone.
const THROTTLE_MAX: Duration = Duration::from_secs(60);
/// Attempts per upload while the remote throttles.
const ATTEMPTS: usize = 3;

/// A remote cache: another `vangod` serving its store as a hub, or an immutable S3-compatible bucket.
pub struct Remote(Kind);

pub(crate) enum Kind {
	Hub(hub::Client),
	S3(s3::Client),
}

impl Remote {
	/// A `vangod` hub at an `http://` (tailnet) or `https://` URL, authenticating with the bearer token
	/// in `token`, reloaded when its modification time changes.
	/// Optional PEM files replace platform roots and supply a client certificate chain and key.
	pub fn hub(url: &str, token: PathBuf, ca: Option<&Path>, identity: Option<&Path>) -> Result<Self> {
		Ok(Self(Kind::Hub(hub::Client::new(url, token, ca, identity)?)))
	}

	/// An immutable S3-compatible bucket at `s3://bucket/prefix`. The standard `AWS_ACCESS_KEY_ID`,
	/// `AWS_SECRET_ACCESS_KEY`, optional `AWS_SESSION_TOKEN`, `AWS_REGION`, and optional
	/// `AWS_ENDPOINT_URL` (such as Cloudflare R2's or Backblaze B2's) configure it.
	pub fn s3(url: &str) -> Result<Self> {
		Ok(Self(Kind::S3(s3::Client::from_env(url)?)))
	}
}

/// Read access to a remote cache, the boundary a peer mesh can later replace or front without changing
/// the local store or the `ActionResult` schema.
pub(crate) trait RemoteCas: Send + Sync {
	/// Resolve an action. A hub pins it and its blobs until the hit is released or lapses.
	fn get_action(
		&self,
		namespace: Namespace,
		key: Digest,
	) -> impl Future<Output = std::result::Result<Option<RemoteHit>, Fault>> + Send;

	/// Write the hit's `blob`th blob, checked against its digest and size, to `dest`. `Fault::Gone`, as
	/// after a lapsed lease or an expired object, is a miss.
	fn get_blob(
		&self,
		namespace: Namespace,
		hit: &RemoteHit,
		blob: usize,
		dest: &Path,
	) -> impl Future<Output = std::result::Result<(), Fault>> + Send;

	/// The newest input sets observed under an invocation key.
	fn get_input_sets(
		&self,
		namespace: Namespace,
		invocation: Digest,
	) -> impl Future<Output = std::result::Result<Vec<InputSet>, Fault>> + Send;
}

/// What remotes store for an action: its result and its blob outputs' digests, in output order. On the
/// wire it is a little-endian length, its JSON, then each inline output's bytes in output order.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Manifest {
	pub result: ActionResult,
	pub blobs: Vec<Digest>,
}

impl Manifest {
	pub fn validate(&self, key: Digest) -> Result<()> {
		if self.result.key != key {
			return Err(Error::Invalid("remote action has another key"));
		}
		validate(&self.result)?;
		if self.blobs.len() != self.blob_ordinals().count() {
			return Err(Error::Invalid("remote action lists the wrong number of blobs"));
		}
		if self.inline_sizes().sum::<u64>() > INLINE_TOTAL {
			return Err(Error::Invalid("remote action carries too many inline bytes"));
		}
		Ok(())
	}

	/// Each blob output's ordinal, in blob order.
	pub fn blob_ordinals(&self) -> impl Iterator<Item = usize> {
		self.result
			.outputs
			.iter()
			.enumerate()
			.filter(|(_, output)| output.size >= INLINE)
			.map(|(ordinal, _)| ordinal)
	}

	/// Each blob's digest and size, in blob order.
	pub fn blob(&self, blob: usize) -> Option<(usize, Digest, u64)> {
		let ordinal = self.blob_ordinals().nth(blob)?;
		Some((ordinal, *self.blobs.get(blob)?, self.result.outputs[ordinal].size))
	}

	fn inline_sizes(&self) -> impl Iterator<Item = u64> {
		self.result
			.outputs
			.iter()
			.map(|output| output.size)
			.filter(|size| *size < INLINE)
	}

	/// Write the manifest and its inline outputs.
	pub fn write(&self, inline: &[Vec<u8>], sink: &mut impl Write) -> Result<()> {
		let json = serde_json::to_vec(self)?;
		if json.len() > FRAME {
			return Err(Error::Invalid("action result exceeds the metadata limit"));
		}
		sink.write_all(&(json.len() as u32).to_le_bytes())?;
		sink.write_all(&json)?;
		for bytes in inline {
			sink.write_all(bytes)?;
		}
		Ok(())
	}

	/// Read and validate a manifest for `key` and its inline outputs.
	pub fn read(key: Digest, source: &mut impl Read) -> Result<(Self, Vec<Vec<u8>>)> {
		let manifest = Self::read_header(key, source)?;
		let inline = manifest
			.inline_sizes()
			.map(|size| {
				let mut bytes = vec![0; size as usize];
				source.read_exact(&mut bytes)?;
				Ok(bytes)
			})
			.collect::<io::Result<_>>()?;
		Ok((manifest, inline))
	}

	/// Read and validate a manifest for `key`, leaving its inline outputs to read.
	pub fn read_header(key: Digest, source: &mut impl Read) -> Result<Self> {
		let mut header = [0; 4];
		source.read_exact(&mut header)?;
		let size = u32::from_le_bytes(header) as usize;
		if size > FRAME {
			return Err(Error::Invalid("remote action exceeds the metadata limit"));
		}
		let mut json = vec![0; size];
		source.read_exact(&mut json)?;
		let manifest: Self = serde_json::from_slice(&json)?;
		manifest.validate(key)?;
		Ok(manifest)
	}
}

/// A remote action and, from a hub, the lease pinning it.
pub(crate) struct RemoteHit {
	pub manifest: Manifest,
	/// Each inline output's bytes, in output order.
	pub inline: Vec<Vec<u8>>,
	pub lease: Option<u64>,
}

/// A local action to publish: its manifest, its inline outputs, and its open blobs in blob order.
pub(crate) struct Publication {
	pub manifest: Manifest,
	pub inline: Vec<Vec<u8>>,
	pub blobs: Vec<File>,
}

/// Why a remote request failed.
#[derive(Debug)]
pub(crate) enum Fault {
	/// The remote does not hold it: a miss.
	Gone,
	/// A connection failed.
	Unreachable(String),
	/// The remote asked for this long a pause (HTTP 429 or 503).
	Throttled(Duration),
	/// The credential lacks the namespace's grant.
	Denied,
	/// The remote rejected the credential itself, as when it expired or is mid-rotation, so a later request
	/// may pass.
	Unauthenticated,
	/// The hub lacks a blob an upload omitted.
	Omitted,
	Failed(String),
}

impl From<reqwest::Error> for Fault {
	fn from(error: reqwest::Error) -> Self {
		if error.is_connect() {
			Self::Unreachable(error.to_string())
		} else {
			Self::Failed(error.to_string())
		}
	}
}

impl From<Error> for Fault {
	fn from(error: Error) -> Self {
		Self::Failed(error.to_string())
	}
}

impl From<io::Error> for Fault {
	fn from(error: io::Error) -> Self {
		Self::Failed(error.to_string())
	}
}

impl std::fmt::Display for Fault {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Gone => write!(f, "not found"),
			Self::Unreachable(reason) => write!(f, "unreachable: {reason}"),
			Self::Throttled(pause) => write!(f, "throttled for {pause:?}"),
			Self::Denied => write!(f, "credential lacks the namespace"),
			Self::Unauthenticated => write!(f, "credential rejected"),
			Self::Omitted => write!(f, "remote lacks an omitted blob"),
			Self::Failed(reason) => write!(f, "{reason}"),
		}
	}
}

/// Turn a remote's failure statuses into faults.
pub(crate) fn status(response: reqwest::Response) -> std::result::Result<reqwest::Response, Fault> {
	use reqwest::StatusCode;
	let status = response.status();
	if status.is_success() {
		return Ok(response);
	}
	Err(match status {
		StatusCode::NOT_FOUND => Fault::Gone,
		StatusCode::UNAUTHORIZED => Fault::Unauthenticated,
		StatusCode::FORBIDDEN => Fault::Denied,
		StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => {
			let pause = response
				.headers()
				.get(http::header::RETRY_AFTER)
				.and_then(|value| value.to_str().ok()?.parse().ok())
				.map_or(Duration::from_secs(1), Duration::from_secs);
			Fault::Throttled(pause.min(THROTTLE_MAX))
		}
		status => Fault::Failed(format!("remote replied {status}")),
	})
}

/// Read a small response body whole, refusing one over `limit` bytes or one that stalls.
pub(crate) async fn small_body(mut response: reqwest::Response, limit: usize) -> std::result::Result<Vec<u8>, Fault> {
	let progress = stream::Progress::new();
	let read = async {
		let mut body = Vec::new();
		while let Some(chunk) = response.chunk().await? {
			progress.tick();
			if body.len() + chunk.len() > limit {
				return Err(Fault::Failed("remote reply is too large".into()));
			}
			body.extend_from_slice(&chunk);
		}
		Ok(body)
	};
	progress.guard(read).await?
}

/// Copy exactly `size` bytes to a new file at `dest`, passing each chunk's length to `charge` before
/// writing it, and return their digest.
pub(crate) fn copy_exact(
	source: &mut impl Read,
	dest: &Path,
	size: u64,
	mut charge: impl FnMut(u64) -> Result<()>,
) -> Result<Digest> {
	let mut file = File::create(dest)?;
	let mut hasher = blake3::Hasher::new();
	let mut buffer = vec![0; 64 * 1024];
	let mut remaining = size;
	while remaining > 0 {
		let want = remaining.min(buffer.len() as u64) as usize;
		let count = source.read(&mut buffer[..want])?;
		if count == 0 {
			return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
		}
		charge(count as u64)?;
		hasher.update(&buffer[..count]);
		file.write_all(&buffer[..count])?;
		remaining -= count as u64;
	}
	Ok(hasher.finalize())
}

/// Copy a whole decoded blob to `dest`, failing unless it is `size` bytes that hash to `digest`.
pub(crate) fn write_blob(source: &mut impl Read, dest: &Path, digest: Digest, size: u64) -> Result<()> {
	let copied = copy_exact(source, dest, size, |_| Ok(()))?;
	stream::expect_end(source)?;
	if copied != digest {
		return Err(Error::Corrupt("remote blob differs from its digest"));
	}
	Ok(())
}

impl Kind {
	/// Publish an action under `namespace`.
	pub async fn put(&self, namespace: Namespace, upload: &Publication) -> std::result::Result<CommitOutcome, Fault> {
		match self {
			Self::Hub(hub) => hub.put(namespace, upload).await,
			Self::S3(s3) => s3.put(namespace, upload).await,
		}
	}

	/// Unpin a hit early. A lease lapses on its own anyway.
	pub async fn release(&self, namespace: Namespace, lease: u64) {
		if let Self::Hub(hub) = self {
			hub.release(namespace, lease).await;
		}
	}

	/// Whether the remote answers at all.
	async fn probe(&self) -> bool {
		match self {
			Self::Hub(hub) => hub.probe().await,
			Self::S3(s3) => s3.probe().await,
		}
	}

	fn backend(&self) -> Backend {
		match self {
			Self::Hub(_) => Backend::Hub,
			Self::S3(_) => Backend::S3,
		}
	}
}

impl RemoteCas for Kind {
	async fn get_action(&self, namespace: Namespace, key: Digest) -> std::result::Result<Option<RemoteHit>, Fault> {
		match self {
			Self::Hub(hub) => hub.get_action(namespace, key).await,
			Self::S3(s3) => s3.get_action(namespace, key).await,
		}
	}

	async fn get_blob(
		&self,
		namespace: Namespace,
		hit: &RemoteHit,
		blob: usize,
		dest: &Path,
	) -> std::result::Result<(), Fault> {
		match self {
			Self::Hub(hub) => hub.get_blob(namespace, hit, blob, dest).await,
			Self::S3(s3) => s3.get_blob(namespace, hit, blob, dest).await,
		}
	}

	async fn get_input_sets(
		&self,
		namespace: Namespace,
		invocation: Digest,
	) -> std::result::Result<Vec<InputSet>, Fault> {
		match self {
			Self::Hub(hub) => hub.get_input_sets(namespace, invocation).await,
			Self::S3(s3) => s3.get_input_sets(namespace, invocation).await,
		}
	}
}

/// A daemon's connection to its remote: the circuit breaker, the restore budget, and the upload queue.
pub(crate) struct Link {
	pub remote: Kind,
	state: Mutex<State>,
	read_denied: Mutex<BTreeSet<Namespace>>,
	/// Restores share this budget. Uploads run on their own workers.
	pub restores: Arc<Semaphore>,
	queue: Mutex<Queue>,
	wake: Notify,
	/// Uploads queued or in flight.
	pending: watch::Sender<u64>,
}

#[derive(Clone, Copy)]
enum State {
	Healthy,
	Throttled(Instant),
	/// A background probe is running.
	Unreachable,
}

/// Whether to send a request now.
pub(crate) enum Gate {
	Open,
	Throttled(Instant),
	Closed,
}

#[derive(Default)]
struct Queue {
	items: VecDeque<(Scope, Digest)>,
	uploads: Uploads,
	denied: BTreeSet<Namespace>,
}

/// How one queued upload ended.
pub(crate) enum Outcome {
	Committed(CommitOutcome),
	Denied,
	Failed,
}

impl Link {
	pub fn new(remote: Remote) -> Self {
		Self {
			remote: remote.0,
			state: Mutex::new(State::Healthy),
			read_denied: Mutex::default(),
			restores: Arc::new(Semaphore::new(RESTORES)),
			queue: Mutex::new(Queue::default()),
			wake: Notify::new(),
			pending: watch::Sender::new(0),
		}
	}

	fn state(&self) -> std::sync::MutexGuard<'_, State> {
		self.state.lock().expect("remote state lock poisoned")
	}

	fn queue(&self) -> std::sync::MutexGuard<'_, Queue> {
		self.queue.lock().expect("upload queue lock poisoned")
	}

	/// Read and write grants differ. Remember only namespace denials, never expired tokens.
	pub fn can_read(&self, scope: Scope) -> bool {
		scope.remote()
			&& !self
				.read_denied
				.lock()
				.expect("read grants lock poisoned")
				.contains(&scope.namespace)
	}

	pub fn read_failed(self: &Arc<Self>, namespace: Namespace, fault: &Fault) {
		if matches!(fault, Fault::Denied) {
			self.read_denied
				.lock()
				.expect("read grants lock poisoned")
				.insert(namespace);
		} else {
			self.note(fault);
		}
	}

	pub fn gate(&self) -> Gate {
		let mut state = self.state();
		match *state {
			State::Healthy => Gate::Open,
			State::Throttled(until) if until <= Instant::now() => {
				*state = State::Healthy;
				Gate::Open
			}
			State::Throttled(until) => Gate::Throttled(until),
			State::Unreachable => Gate::Closed,
		}
	}

	/// Update the breaker from a failed request. One connection failure closes it until a background
	/// probe, every `BACKOFF`, reaches the remote again.
	pub fn note(self: &Arc<Self>, fault: &Fault) {
		let mut state = self.state();
		match fault {
			Fault::Unreachable(reason) if !matches!(*state, State::Unreachable) => {
				eprintln!("vangod: remote cache unreachable, retrying in {BACKOFF:?}: {reason}");
				*state = State::Unreachable;
				let link = self.clone();
				tokio::spawn(async move {
					loop {
						sleep(BACKOFF).await;
						if link.remote.probe().await {
							*link.state() = State::Healthy;
							return;
						}
					}
				});
			}
			Fault::Throttled(pause) if !matches!(*state, State::Unreachable) => {
				*state = State::Throttled(Instant::now() + *pause);
			}
			_ => {}
		}
	}

	pub fn status(&self) -> RemoteStatus {
		let health = match self.gate() {
			Gate::Open => Health::Healthy,
			Gate::Throttled(_) => Health::Throttled,
			Gate::Closed => Health::Unreachable,
		};
		RemoteStatus {
			backend: self.remote.backend(),
			health,
			queued: *self.pending.borrow(),
			uploads: self.queue().uploads,
		}
	}

	/// Queue a committed action's upload, unless its namespace was denied or the queue is full.
	pub fn enqueue(&self, scope: Scope, key: Digest) {
		let mut queue = self.queue();
		if queue.denied.contains(&scope.namespace) {
			queue.uploads.denied += 1;
			return;
		}
		if queue.items.len() >= QUEUED {
			queue.uploads.failed += 1;
			return;
		}
		queue.items.push_back((scope, key));
		self.pending.send_modify(|pending| *pending += 1);
		drop(queue);
		self.wake.notify_one();
	}

	/// Take the next queued upload, waiting for one.
	pub async fn next(&self) -> (Scope, Digest) {
		loop {
			let notified = self.wake.notified();
			if let Some(item) = self.queue().items.pop_front() {
				return item;
			}
			notified.await;
		}
	}

	pub fn finish(&self, scope: Scope, outcome: Outcome) {
		let mut queue = self.queue();
		match outcome {
			Outcome::Committed(CommitOutcome::Stored) => queue.uploads.stored += 1,
			Outcome::Committed(CommitOutcome::AlreadyPresent) => queue.uploads.present += 1,
			Outcome::Denied => {
				queue.uploads.denied += 1;
				queue.denied.insert(scope.namespace);
			}
			Outcome::Failed => queue.uploads.failed += 1,
		}
		drop(queue);
		self.pending.send_modify(|pending| *pending -= 1);
	}

	/// Wait until every queued upload has finished, returning the counts since startup.
	pub async fn flush(&self) -> Uploads {
		let mut pending = self.pending.subscribe();
		// The sender lives as long as this link.
		let _ = pending.wait_for(|pending| *pending == 0).await;
		self.queue().uploads
	}

	/// Publish one action, waiting out throttling for up to `ATTEMPTS` tries.
	pub async fn publish(self: &Arc<Self>, namespace: Namespace, upload: &Publication) -> Outcome {
		for _ in 0..ATTEMPTS {
			match self.gate() {
				Gate::Open => {}
				Gate::Throttled(until) => {
					tokio::time::sleep_until(until).await;
					continue;
				}
				Gate::Closed => return Outcome::Failed,
			}
			match self.remote.put(namespace, upload).await {
				Ok(outcome) => return Outcome::Committed(outcome),
				Err(Fault::Denied) => return Outcome::Denied,
				Err(fault) => {
					self.note(&fault);
					if !matches!(fault, Fault::Throttled(_)) {
						eprintln!("vangod: remote upload failed: {fault}");
						return Outcome::Failed;
					}
				}
			}
		}
		Outcome::Failed
	}
}

#[cfg(test)]
mod test;
