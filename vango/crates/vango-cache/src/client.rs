use std::{
	io::{self, Read},
	path::PathBuf,
};

use tokio::{
	io::AsyncReadExt,
	task::spawn_blocking,
	time::{Instant, interval_at},
};

use crate::{
	ActionResult, CommitOutcome, Digest, Endpoint, Error, Gc, InputSet, Namespace, Payload, RestoreMethod, Result,
	Stats, Submission,
	ipc::Stream,
	model::{CachedOutput, INLINE, RECENT_SETS},
	protocol::{CHUNK, IDLE, Offer, Reply, Request, Restore, read_bytes, reply, send, write_bytes},
	restore::Source,
};

/// Connects actions in a single namespace through an authenticated local endpoint.
#[derive(Clone, Debug)]
pub struct Client {
	endpoint: Endpoint,
	namespace: Namespace,
}

/// A resolved action whose blobs remain pinned until the transfer ends.
pub struct CacheHit {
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

	/// Check that the daemon accepts administrator requests.
	pub async fn status(&self) -> Result<()> {
		let mut stream = self.request(Request::Status).await?;
		ready(&mut stream).await
	}

	/// Read daemon-wide local and remote hit counters and saved compile CPU time.
	pub async fn stats(&self) -> Result<Stats> {
		let mut stream = self.request(Request::Stats).await?;
		match reply(&mut stream).await? {
			Reply::Stats(stats) => Ok(stats),
			_ => Err(unexpected()),
		}
	}

	/// Evict oldest unpinned results until the cache reaches the requested retained size.
	pub async fn gc(&self, retain: u64) -> Result<Gc> {
		let mut stream = self.request(Request::Gc { retain }).await?;
		match reply_after_wait(&mut stream).await? {
			Reply::Gc(gc) => Ok(gc),
			_ => Err(unexpected()),
		}
	}

	/// Resolve an action key computed with that invocation's complete inputs.
	pub async fn lookup(&self, key: Digest) -> Result<Option<CacheHit>> {
		let mut stream = self
			.request(Request::Get {
				namespace: self.namespace,
				key,
			})
			.await?;
		match reply_after_wait(&mut stream).await? {
			Reply::Hit(result) if result.key == key => Ok(Some(CacheHit { stream, result })),
			Reply::Miss => Ok(None),
			_ => Err(unexpected()),
		}
	}

	/// Read the newest observations under a pre-discovery invocation key.
	pub async fn input_sets(&self, invocation: Digest) -> Result<Vec<InputSet>> {
		let mut stream = self
			.request(Request::Inputs {
				namespace: self.namespace,
				invocation,
			})
			.await?;
		let mut sets = Vec::new();
		loop {
			match reply(&mut stream).await? {
				Reply::InputSet(set) if sets.len() < RECENT_SETS as usize => sets.push(set),
				Reply::Ready => return Ok(sets),
				_ => return Err(unexpected()),
			}
		}
	}

	/// Stream and atomically publish a completed action.
	pub async fn commit(&self, submission: Submission) -> Result<CommitOutcome> {
		let (offer, payloads) = prepare(submission).await?;
		let mut stream = self
			.request(Request::Commit {
				namespace: self.namespace,
				offer,
			})
			.await?;
		upload(&mut stream, payloads).await
	}

	/// Elect a producer for a cold non-workspace dependency.
	pub async fn claim(&self, invocation: Digest) -> Result<Claim> {
		let mut stream = self
			.request(Request::Claim {
				namespace: self.namespace,
				invocation,
			})
			.await?;
		match reply(&mut stream).await? {
			Reply::Produce => Ok(Claim::Produce(Producer { stream, invocation })),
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
		// A healthy producer can compile longer than the idle timeout of an IPC frame.
		let first = self.stream.read_u8().await?;
		let reply: Reply = crate::protocol::receive_started(&mut self.stream, first).await?;
		drop(self.stream);
		let key = match reply {
			Reply::Published(Some(key)) => key,
			Reply::Published(None) => return Ok(None),
			Reply::Refused(reason) => return Err(Error::Refused(reason)),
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
	/// Publish the result and observed inputs for this producer's invocation.
	pub async fn publish(mut self, submission: Submission) -> Result<CommitOutcome> {
		if submission
			.observation
			.as_ref()
			.map(|observation| observation.invocation)
			!= Some(self.invocation)
		{
			return Err(Error::Invalid("claimed invocation must publish its observed inputs"));
		}
		let (offer, payloads) = prepare(submission).await?;
		send(&mut self.stream, &offer).await?;
		upload(&mut self.stream, payloads).await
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
		match reply(&mut self.stream).await? {
			Reply::Inline if size < INLINE => {
				let mut data = vec![0; size as usize];
				read_bytes(&mut self.stream, &mut data).await?;
				Ok(Source::Inline(data))
			}
			#[cfg(unix)]
			Reply::Blob if size >= INLINE => {
				let file = crate::ipc::receive_file(&self.stream).await?;
				Ok(Source::File(file))
			}
			#[cfg(windows)]
			Reply::Blob(path) if size >= INLINE => {
				let file = std::fs::File::open(&path)?;
				Ok(Source::File(file))
			}
			_ => Err(unexpected()),
		}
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

async fn reply_after_wait(stream: &mut Stream) -> Result<Reply> {
	match reply(stream).await? {
		Reply::Waiting => {
			let first = stream.read_u8().await?;
			match crate::protocol::receive_started(stream, first).await? {
				Reply::Refused(reason) => Err(Error::Refused(reason)),
				result => Ok(result),
			}
		}
		result => Ok(result),
	}
}

async fn prepare(submission: Submission) -> Result<(Offer, Vec<(u64, Payload)>)> {
	let mut outputs = Vec::with_capacity(submission.outputs.len());
	let mut payloads = Vec::with_capacity(submission.outputs.len());
	for output in submission.outputs {
		let size = match &output.payload {
			Payload::Bytes(bytes) => bytes.len() as u64,
			Payload::File(path) => {
				let metadata = tokio::fs::metadata(path).await?;
				if !metadata.is_file() {
					return Err(Error::Invalid("output payload must be a regular file"));
				}
				metadata.len()
			}
		};
		outputs.push(CachedOutput {
			artifact: output.artifact,
			mode: output.mode,
			size,
		});
		payloads.push((size, output.payload));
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

async fn upload(stream: &mut Stream, payloads: Vec<(u64, Payload)>) -> Result<CommitOutcome> {
	ready(stream).await?;
	let mut buffer = vec![0; CHUNK];
	for (size, payload) in payloads {
		match payload {
			Payload::Bytes(data) => write_bytes(stream, &data).await?,
			Payload::File(path) => {
				let mut file = tokio::fs::File::open(path).await?;
				let mut remaining = size;
				while remaining > 0 {
					let count = remaining.min(buffer.len() as u64) as usize;
					file.read_exact(&mut buffer[..count]).await?;
					write_bytes(stream, &buffer[..count]).await?;
					remaining -= count as u64;
				}
				if file.read(&mut buffer[..1]).await? != 0 {
					return Err(Error::Invalid("output grew during upload"));
				}
			}
		}
	}
	send(stream, &()).await?;
	match reply(stream).await? {
		Reply::Committed(outcome) => Ok(outcome),
		_ => Err(unexpected()),
	}
}

fn unexpected() -> Error {
	Error::Corrupt("unexpected cache protocol reply")
}
