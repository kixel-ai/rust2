use std::{
	collections::VecDeque,
	io::{self, Read},
	path::PathBuf,
};

use tokio::{
	io::AsyncReadExt,
	task::spawn_blocking,
	time::{Instant, interval_at, timeout},
};

use crate::{
	ActionResult, CommitOutcome, Digest, Endpoint, Error, Gc, InputSet, Mode, Namespace, Payload, RestoreMethod,
	Result, Stats, Status, Submission, Uploads,
	ipc::Stream,
	model::{CachedOutput, INLINE, RECENT_SETS},
	protocol::{
		CHUNK, CLAIM, IDLE, InputQuery, Offer, Reply, Request, Restore, failure, idle, read_whole, receive_started,
		reply, send, write_whole,
	},
	restore::Source,
};

#[derive(Clone, Copy)]
enum Lifetime {
	Locked,
	Detached,
}

enum FileSource {
	Path(PathBuf),
	Open(tokio::fs::File),
}

enum Upload {
	Bytes(Vec<u8>),
	/// A file and the modification time it had when measured, which an in-place rewrite moves later.
	File(FileSource, Option<std::time::SystemTime>),
}

/// A commit the daemon has accepted and counts as in flight, with every output already open, so the
/// producer may return before streaming them and later renames of its outputs do not change what it
/// uploads.
pub struct Commit {
	stream: Stream,
	payloads: Vec<(u64, Upload)>,
}

impl Commit {
	/// Stream the outputs and read the commit's outcome. An output whose length changed or whose
	/// modification time moved later since `begin`, as an in-place write leaves it, fails the upload, and
	/// the daemon commits nothing.
	pub async fn finish(mut self) -> Result<CommitOutcome> {
		upload(&mut self.stream, self.payloads).await
	}
}

/// Connects actions in a single namespace through an authenticated local endpoint.
#[derive(Clone, Debug)]
pub struct Client {
	endpoint: Endpoint,
	pub(crate) namespace: Namespace,
}

/// Recent observations across readable namespaces, local before remote.
pub struct InputSearch<'a> {
	invocation: Digest,
	sets: VecDeque<InputSet>,
	remotes: Vec<(&'a Client, Vec<Digest>)>,
}

impl<'a> InputSearch<'a> {
	/// Collect local observations without querying any remote.
	pub async fn new(clients: &'a [Client], invocation: Digest) -> Result<Self> {
		let mut sets = VecDeque::new();
		let mut remotes = Vec::new();
		for client in clients {
			let (local, retry) = client.inputs(invocation, false, InputQuery::Local).await?;
			for set in local {
				if !sets.contains(&set) {
					sets.push_back(set);
				}
			}
			if let Some(seen) = retry {
				remotes.push((client, seen));
			}
		}
		Ok(Self {
			invocation,
			sets,
			remotes,
		})
	}

	/// Fetch another batch only after exhausting the local candidates.
	pub async fn next(&mut self) -> Result<Option<InputSet>> {
		if self.sets.is_empty() {
			for (client, seen) in self.remotes.drain(..) {
				let (sets, _) = client.inputs(self.invocation, false, InputQuery::Remote(seen)).await?;
				for set in sets {
					if !self.sets.contains(&set) {
						self.sets.push_back(set);
					}
				}
			}
		}
		Ok(self.sets.pop_front())
	}

	/// A matching observation rules out further remote discovery even when its action is missing.
	pub fn matched(&mut self) {
		self.remotes.clear();
	}
}

/// A resolved action whose blobs remain pinned until the transfer ends.
pub struct CacheHit {
	/// Older daemons did not distinguish remote fetches.
	pub source: Option<crate::Source>,
	stream: Stream,
	result: ActionResult,
}

/// The result of electing a producer for a cold invocation.
pub enum Claim {
	Produce(Producer),
	Wait(Waiter),
}

/// An invocation already being built by another producer.
pub struct Waiter {
	client: Client,
	stream: Stream,
	invocation: Digest,
}

/// The elected producer's connection. Dropping it wakes the waiters.
pub struct Producer {
	client: Client,
	stream: Stream,
	invocation: Digest,
}

impl Client {
	/// Bind requests to a namespace. The daemon checks each operation against the endpoint's role.
	pub fn new(endpoint: Endpoint, namespace: Namespace) -> Self {
		Self { endpoint, namespace }
	}

	async fn request(&self, request: Request) -> Result<Stream> {
		let mut stream = self.endpoint.connect().await?;
		send(&mut stream, &request).await?;
		Ok(stream)
	}

	/// Check that the daemon accepts administrator requests, and read its remote cache's state.
	pub async fn status(&self) -> Result<Status> {
		let mut stream = self.request(Request::Status).await?;
		match reply(&mut stream).await? {
			Reply::Status(status) => Ok(status),
			_ => Err(unexpected()),
		}
	}

	/// Wait until every accepted commit has settled and every commit queued for the remote cache has
	/// uploaded or failed, as before an ephemeral runner ends, and return remote upload counts since the
	/// daemon started (all zero without a remote).
	pub async fn flush(&self) -> Result<Uploads> {
		let mut stream = self.request(Request::Flush).await?;
		let Reply::Waiting = reply(&mut stream).await? else {
			return Err(unexpected());
		};
		// Uploads can outlast an IPC frame's idle timeout.
		match slow_reply(&mut stream).await? {
			Reply::Flushed(uploads) => Ok(uploads),
			_ => Err(unexpected()),
		}
	}

	/// Sample cumulative counters without reading store inventory.
	pub async fn counters(&self) -> Result<crate::Counters> {
		let mut stream = self.request(Request::Counters).await?;
		match reply(&mut stream).await? {
			Reply::Counters(counters) => Ok(counters),
			_ => Err(unexpected()),
		}
	}

	/// Read daemon-wide local and remote hit counters and saved compile CPU time.
	pub async fn stats(&self) -> Result<Stats> {
		let mut stream = self.request(Request::Stats).await?;
		match reply(&mut stream).await? {
			Reply::Stats(stats) => Ok(stats),
			_ => Err(unexpected()),
		}
	}

	/// Evict oldest unpinned results until the cache reaches the retained size, by default the daemon's
	/// byte budget.
	pub async fn gc(&self, retain: Option<u64>) -> Result<Gc> {
		let mut stream = self.request(Request::Gc { retain }).await?;
		let Reply::Waiting = reply(&mut stream).await? else {
			return Err(unexpected());
		};
		// Collection can outlast an IPC frame's idle timeout.
		match slow_reply(&mut stream).await? {
			Reply::Gc(gc) => Ok(gc),
			_ => Err(unexpected()),
		}
	}

	/// Resolve an action key computed with that invocation's complete inputs, fetching a local miss
	/// from the daemon's remote cache if it has one. `Error::Busy` means the daemon's store work pool or
	/// this socket's buffers stayed full for their bounded wait; compile locally.
	pub async fn lookup(&self, key: Digest) -> Result<Option<CacheHit>> {
		self.get(key, false).await
	}

	/// Resolve a local-only result without consulting the remote.
	pub async fn lookup_local(&self, key: Digest) -> Result<Option<CacheHit>> {
		self.get(key, true).await
	}

	async fn get(&self, key: Digest, local_only: bool) -> Result<Option<CacheHit>> {
		let mut stream = self
			.request(Request::Get {
				local_only,
				namespace: self.namespace,
				provenance: true,
				key,
			})
			.await?;
		// A remote fetch can outlast an IPC frame's idle timeout. It fails once it stops making progress.
		let (source, result) = match slow_reply(&mut stream).await? {
			Reply::Located(source, result) => (Some(source), result),
			Reply::Hit(result) => (None, result),
			Reply::Miss => return Ok(None),
			_ => return Err(unexpected()),
		};
		let result: ActionResult = serde_json::from_str(result.get())?;
		if result.key != key {
			return Err(unexpected());
		}
		Ok(Some(CacheHit { stream, result, source }))
	}

	/// Read the newest observations under a pre-discovery invocation key.
	pub async fn input_sets(&self, invocation: Digest) -> Result<Vec<InputSet>> {
		Ok(self.inputs(invocation, false, InputQuery::Automatic).await?.0)
	}

	/// Read local-only observations without consulting the remote.
	pub async fn input_sets_local(&self, invocation: Digest) -> Result<Vec<InputSet>> {
		Ok(self.inputs(invocation, true, InputQuery::Automatic).await?.0)
	}

	async fn inputs(
		&self,
		invocation: Digest,
		local_only: bool,
		query: InputQuery,
	) -> Result<(Vec<InputSet>, Option<Vec<Digest>>)> {
		let limit = match &query {
			InputQuery::Remote(seen) => RECENT_SETS as usize - seen.len(),
			_ => RECENT_SETS as usize,
		};
		let local = matches!(query, InputQuery::Local);
		let mut stream = self
			.request(Request::Inputs {
				local_only,
				namespace: self.namespace,
				invocation,
				query,
			})
			.await?;
		let mut sets = Vec::new();
		let mut seen = Vec::new();
		loop {
			// Remote discovery can outlast one IPC frame's idle timeout.
			match slow_reply(&mut stream).await? {
				Reply::InputSet(set) if sets.len() < limit => {
					if local {
						seen.push(blake3::hash(set.get().as_bytes()));
					}
					sets.push(serde_json::from_str(set.get())?)
				}
				Reply::RemoteAvailable if local && sets.len() < limit => return Ok((sets, Some(seen))),
				Reply::Ready => return Ok((sets, None)),
				_ => return Err(unexpected()),
			}
		}
	}

	/// Stream one file at a time. The caller must protect the outputs until publication finishes.
	pub async fn commit(&self, submission: Submission) -> Result<CommitOutcome> {
		// More simultaneous transfers than the daemon has streaming buffers only queue work.
		static TRANSFERS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(crate::daemon::BUFFERS_PER_SOCKET);
		let _transfer = TRANSFERS.acquire().await.expect("transfer pool stays open");
		self.offer(submission, Lifetime::Locked).await?.finish().await
	}

	/// Open a completed action's outputs and have the daemon accept its offer, leaving the upload to
	/// `Commit::finish`.
	pub async fn begin(&self, submission: Submission) -> Result<Commit> {
		self.offer(submission, Lifetime::Detached).await
	}

	async fn offer(&self, submission: Submission, lifetime: Lifetime) -> Result<Commit> {
		let local_only = submission.local_only;
		let (offer, payloads) = prepare(submission, lifetime).await?;
		let mut stream = self
			.request(Request::Commit {
				local_only,
				namespace: self.namespace,
				offer,
			})
			.await?;
		ready(&mut stream).await?;
		Ok(Commit { stream, payloads })
	}

	/// Elect a producer for a cold non-workspace dependency. A claim lapses after ten minutes: its
	/// waiters compile locally, and the producer's `publish` commits its result without the claim.
	pub async fn claim(&self, invocation: Digest) -> Result<Claim> {
		let mut stream = self
			.request(Request::Claim {
				namespace: self.namespace,
				invocation,
			})
			.await?;
		match reply(&mut stream).await? {
			Reply::Produce => Ok(Claim::Produce(Producer {
				client: self.clone(),
				stream,
				invocation,
			})),
			Reply::Waiting => Ok(Claim::Wait(Waiter {
				client: self.clone(),
				stream,
				invocation,
			})),
			_ => Err(unexpected()),
		}
	}
}

impl Waiter {
	/// Wait for publication and reuse it only after validating the inputs in this worktree.
	pub async fn wait(
		mut self,
		hash_input: impl FnMut(&str) -> io::Result<Digest> + Send + 'static,
	) -> Result<Option<CacheHit>> {
		// A healthy producer can compile longer than the idle timeout of an IPC frame, and the daemon
		// releases waiters when the claim lapses.
		let first = timeout(CLAIM + IDLE, self.stream.read_u8())
			.await
			.map_err(|_| idle())??;
		let reply = failure(receive_started(&mut self.stream, first).await?)?;
		drop(self.stream);
		let key = match reply {
			Reply::Published(Some(key)) => key,
			Reply::Published(None) => return Ok(None),
			_ => return Err(unexpected()),
		};
		let Some(mut hit) = self.client.lookup(key).await? else {
			return Ok(None);
		};
		let inputs = hit
			.result
			.observation
			.as_ref()
			.filter(|observation| observation.invocation == self.invocation)
			.map(|observation| observation.inputs.clone());
		if let Some(inputs) = inputs
			&& hit.work(move || inputs.matches(hash_input)).await?
		{
			return Ok(Some(hit));
		}
		hit.finish(false).await?;
		Ok(None)
	}
}

impl Producer {
	/// Publish the result and observed inputs for this producer's invocation. After the claim lapses,
	/// this commits the result as `Client::commit` does.
	pub async fn publish(self, submission: Submission) -> Result<CommitOutcome> {
		self.offer(submission, Lifetime::Locked).await?.finish().await
	}

	/// `publish`, leaving the upload to `Commit::finish`. Waiters stay parked until it finishes.
	pub async fn begin(self, submission: Submission) -> Result<Commit> {
		self.offer(submission, Lifetime::Detached).await
	}

	async fn offer(mut self, submission: Submission, lifetime: Lifetime) -> Result<Commit> {
		if submission.local_only {
			return Err(Error::Invalid("claims publish shared results"));
		}
		if submission
			.observation
			.as_ref()
			.map(|observation| observation.invocation)
			!= Some(self.invocation)
		{
			return Err(Error::Invalid("claimed invocation must publish its observed inputs"));
		}
		let (offer, payloads) = prepare(submission, lifetime).await?;
		let claimed = match send(&mut self.stream, &offer).await {
			Ok(()) => ready(&mut self.stream).await,
			Err(error) => Err(error),
		};
		match claimed {
			Ok(()) => Ok(Commit {
				stream: self.stream,
				payloads,
			}),
			// The daemon closes a lapsed claim's session.
			Err(Error::Io(error))
				if matches!(
					error.kind(),
					io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe
				) =>
			{
				let namespace = self.client.namespace;
				let mut stream = self
					.client
					.request(Request::Commit {
						namespace,
						offer,
						local_only: false,
					})
					.await?;
				ready(&mut stream).await?;
				Ok(Commit { stream, payloads })
			}
			Err(error) => Err(error),
		}
	}
}

impl CacheHit {
	/// Inspect the result's output list and observations.
	pub fn result(&self) -> &ActionResult {
		&self.result
	}

	/// Read an output while keeping its lease live.
	pub async fn read<T: Send + 'static>(
		&mut self,
		index: usize,
		read: impl FnOnce(&mut dyn Read) -> io::Result<T> + Send + 'static,
	) -> Result<T> {
		let source = self.source(index).await?;
		self.work(move || read(&mut source.read())).await
	}

	/// Restore one output beside its destination and atomically replace the destination.
	pub async fn restore(&mut self, index: usize, destination: PathBuf) -> Result<RestoreMethod> {
		let output = self.result.outputs.get(index).ok_or(Error::Invalid("unknown output"))?;
		let (mode, size) = (output.mode, output.size);
		let source = self.source(index).await?;
		self.work(move || source.restore(&destination, mode, size)).await
	}

	/// Release the lease and record CPU savings when the caller used the result.
	pub async fn finish(mut self, used: bool) -> Result<()> {
		send(&mut self.stream, &Restore::Finish { used }).await?;
		ready(&mut self.stream).await
	}

	async fn source(&mut self, index: usize) -> Result<Source> {
		let size = self
			.result
			.outputs
			.get(index)
			.ok_or(Error::Invalid("unknown output"))?
			.size;
		send(&mut self.stream, &Restore::Read { index }).await?;
		let file = match reply(&mut self.stream).await? {
			Reply::Inline if size < INLINE => {
				let mut data = vec![0; size as usize];
				read_whole(&mut self.stream, &mut data).await?;
				return Ok(Source::Inline(data));
			}
			#[cfg(unix)]
			Reply::Blob if size >= INLINE => crate::ipc::receive_file(&self.stream).await?,
			// The daemon admits only its own account, which may open its store's files.
			#[cfg(windows)]
			Reply::Blob(path) if size >= INLINE => std::fs::File::open(&path)?,
			_ => return Err(unexpected()),
		};
		let metadata = file.metadata()?;
		if !metadata.is_file() || metadata.len() != size {
			return Err(Error::Corrupt("cache blob differs from its record"));
		}
		Ok(Source::File(file))
	}

	async fn work<T: Send + 'static>(&mut self, work: impl FnOnce() -> io::Result<T> + Send + 'static) -> Result<T> {
		let mut task = spawn_blocking(work);
		let period = IDLE / 3;
		let mut heartbeat = interval_at(Instant::now() + period, period);
		loop {
			tokio::select! {
				result = &mut task => return Ok(result??),
				_ = heartbeat.tick() => send(&mut self.stream, &Restore::KeepAlive).await?,
			}
		}
	}
}

async fn ready(stream: &mut Stream) -> Result<()> {
	match reply(stream).await? {
		Reply::Ready => Ok(()),
		_ => Err(unexpected()),
	}
}

async fn prepare(submission: Submission, lifetime: Lifetime) -> Result<(Offer, Vec<(u64, Upload)>)> {
	let mut outputs = Vec::with_capacity(submission.outputs.len());
	let mut payloads = Vec::with_capacity(submission.outputs.len());
	for output in submission.outputs {
		let (size, mode, upload) = match output.payload {
			Payload::Bytes { data, mode } => (data.len() as u64, mode, Upload::Bytes(data)),
			Payload::File(path) => {
				let (file, metadata) = match lifetime {
					Lifetime::Locked => {
						let metadata = tokio::fs::metadata(&path).await?;
						(FileSource::Path(path), metadata)
					}
					Lifetime::Detached => {
						let file = tokio::fs::File::open(path).await?;
						let metadata = file.metadata().await?;
						(FileSource::Open(file), metadata)
					}
				};
				if !metadata.is_file() {
					return Err(Error::Invalid("output payload must be a regular file"));
				}
				let modified = metadata.modified().ok();
				(metadata.len(), file_mode(&metadata)?, Upload::File(file, modified))
			}
		};
		outputs.push(CachedOutput {
			artifact: output.artifact,
			mode,
			size,
		});
		payloads.push((size, upload));
	}
	let offer = Offer {
		result: ActionResult {
			key: submission.key,
			observation: submission.observation,
			cpu_time: submission.cpu_time,
			outputs,
		},
	};
	offer.validate()?;
	Ok((offer, payloads))
}

#[cfg(unix)]
fn file_mode(metadata: &std::fs::Metadata) -> Result<Mode> {
	use std::os::unix::fs::PermissionsExt;
	Mode::new(metadata.permissions().mode() & 0o777)
}

#[cfg(windows)]
fn file_mode(metadata: &std::fs::Metadata) -> Result<Mode> {
	Ok(if metadata.permissions().readonly() {
		Mode::READ_ONLY
	} else {
		Mode::WRITABLE
	})
}

async fn needed(stream: &mut Stream, digest: Digest) -> Result<bool> {
	write_whole(stream, digest.as_bytes()).await?;
	match slow_reply(stream).await? {
		Reply::Ready => Ok(true),
		Reply::Omit => Ok(false),
		_ => Err(unexpected()),
	}
}

/// Stream the outputs in chunks once the daemon is ready for them, then read its commit outcome.
async fn upload(stream: &mut Stream, payloads: Vec<(u64, Upload)>) -> Result<CommitOutcome> {
	let mut buffer = vec![0; 4 * CHUNK];
	for (size, payload) in payloads {
		match payload {
			Upload::Bytes(data) => {
				if size >= INLINE && !needed(stream, blake3::hash(&data)).await? {
					continue;
				}
				for chunk in data.chunks(4 * CHUNK) {
					write_whole(stream, chunk).await?;
				}
			}
			Upload::File(source, modified) => {
				let mut file = match source {
					FileSource::Path(path) => tokio::fs::File::open(path).await?,
					FileSource::Open(file) => file,
				};
				let mut remaining = size;
				if size >= INLINE {
					let mut source = file.into_std().await;
					let (source, digest) = spawn_blocking(move || {
						use std::io::Seek;
						let digest = blake3::Hasher::new()
							.update_reader((&mut source).take(size))?
							.finalize();
						source.rewind()?;
						Ok::<_, io::Error>((source, digest))
					})
					.await??;
					file = tokio::fs::File::from_std(source);
					if !needed(stream, digest).await? {
						remaining = 0;
					}
				}
				let sent = remaining != 0 || size == 0;
				while remaining > 0 {
					let count = remaining.min(buffer.len() as u64) as usize;
					file.read_exact(&mut buffer[..count]).await?;
					write_whole(stream, &buffer[..count]).await?;
					remaining -= count as u64;
				}
				if sent && file.read(&mut buffer[..1]).await? != 0 {
					return Err(Error::Invalid("output grew during upload"));
				}
				// Dropping the stream before its final frame discards the staged upload. A write moves the
				// modification time later, while Cargo sets a check build's outputs back to the job's start
				// once rustc exits, leaving their bytes as measured.
				let metadata = file.metadata().await?;
				let rewritten = match (modified, metadata.modified().ok()) {
					(Some(measured), Some(now)) => now > measured,
					(measured, now) => measured != now,
				};
				if metadata.len() != size || rewritten {
					return Err(Error::Invalid("output changed during upload"));
				}
			}
		}
	}
	send(stream, &()).await?;
	committed(stream).await
}

/// Read a reply the daemon may take longer than an IPC frame's idle timeout to start.
async fn slow_reply(stream: &mut Stream) -> Result<Reply> {
	let first = stream.read_u8().await?;
	failure(receive_started(stream, first).await?)
}

/// Read a streamed upload's outcome. The daemon finishes the upload however long its pool stays full, so
/// the outcome can outlast an IPC frame's idle timeout.
pub(crate) async fn committed(stream: &mut Stream) -> Result<CommitOutcome> {
	match slow_reply(stream).await? {
		Reply::Committed(outcome) => Ok(outcome),
		_ => Err(unexpected()),
	}
}

fn unexpected() -> Error {
	Error::Corrupt("unexpected cache protocol reply")
}
