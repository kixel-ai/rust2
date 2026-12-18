use std::{collections::BTreeSet, io, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;
use tokio::{
	io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
	sync::{OwnedSemaphorePermit, Semaphore},
	time::timeout,
};

use crate::{
	ActionResult, CommitOutcome, Counters, Digest, Error, Gc, Namespace, Result, Source, Stats, Status, Uploads,
	model::FRAME,
};

/// The longest one message, or each MiB of an upload, may take.
pub(crate) const IDLE: Duration = Duration::from_secs(30);
/// The longest the daemon waits for a pool slot or a socket's buffer permit before it replies `Busy`.
pub(crate) const QUEUE: Duration = Duration::from_secs(5);
/// The largest message the daemon reads without a buffer permit.
pub(crate) const SMALL: usize = 16 * 1024;
/// The longest a dedup claim stays parked before its waiters compile locally.
pub(crate) const CLAIM: Duration = Duration::from_secs(10 * 60);
pub(crate) const CHUNK: usize = 64 * 1024;

#[derive(Deserialize, Serialize)]
pub(crate) struct Offer {
	pub result: ActionResult,
}

impl Offer {
	pub fn validate(&self) -> Result<u64> {
		validate(&self.result)
	}
}

/// Check a result's output names are unique, returning its total output size.
pub(crate) fn validate(result: &ActionResult) -> Result<u64> {
	let mut names = BTreeSet::new();
	let mut size = 0_u64;
	for output in &result.outputs {
		if !names.insert(&output.artifact) {
			return Err(Error::Invalid("duplicate output name"));
		}
		size = size
			.checked_add(output.size)
			.ok_or(Error::Invalid("action size overflow"))?;
	}
	Ok(size)
}

#[derive(Default, Deserialize, Serialize)]
pub(crate) enum InputQuery {
	/// Legacy clients ask for remote sets only on an empty store.
	#[default]
	Automatic,
	Local,
	/// Digests of the observations already tried, in the daemon's JSON encoding.
	Remote(Vec<Digest>),
}

#[derive(Deserialize, Serialize)]
pub(crate) enum Request {
	Status,
	Flush,
	Counters,
	Stats,
	Gc {
		retain: Option<u64>,
	},
	// Older daemons ignore unknown fields. Distinct tags keep them from publishing local-only data.
	#[serde(rename = "GetV2")]
	Get {
		namespace: Namespace,
		key: Digest,
		#[serde(default)]
		provenance: bool,
		local_only: bool,
	},
	#[serde(rename = "InputsV2")]
	Inputs {
		namespace: Namespace,
		invocation: Digest,
		local_only: bool,
		#[serde(default)]
		query: InputQuery,
	},
	#[serde(rename = "ClaimV3")]
	Claim {
		namespace: Namespace,
		invocation: Digest,
	},
	#[serde(rename = "CommitV3")]
	Commit {
		namespace: Namespace,
		offer: Offer,
		local_only: bool,
	},
}

#[derive(Deserialize, Serialize)]
pub(crate) enum Restore {
	Read { index: usize },
	KeepAlive,
	Finish { used: bool },
}

#[derive(Deserialize, Serialize)]
pub(crate) enum Reply {
	RemoteAvailable,
	/// After a large output's raw BLAKE3 digest, omit its bytes. Ready requests them instead.
	Omit,
	Ready,
	Status(Status),
	Flushed(Uploads),
	Refused(String),
	Busy,
	Corrupt,
	Stats(Stats),
	Counters(Counters),
	Located(Source, Box<RawValue>),
	Gc(Gc),
	/// An `ActionResult`, spliced from the stored record.
	Hit(Box<RawValue>),
	Miss,
	/// An `InputSet`, spliced from the stored observation.
	InputSet(Box<RawValue>),
	Produce,
	Waiting,
	Published(Option<Digest>),
	Committed(CommitOutcome),
	Inline,
	#[cfg(unix)]
	Blob,
	#[cfg(windows)]
	Blob(std::path::PathBuf),
}

/// A stored record can fill the metadata budget before the daemon wraps it for a client.
pub(crate) const REPLY_FRAME: usize = FRAME + r#"{"Located":["Remote",]}"#.len();

/// Encode a message behind its little-endian length.
pub(crate) fn frame(value: &impl Serialize, limit: usize) -> Result<Vec<u8>> {
	let mut frame = vec![0; 4];
	serde_json::to_writer(&mut frame, value)?;
	let size = frame.len() - 4;
	if size > limit {
		return Err(Error::Invalid("cache message exceeds frame limit"));
	}
	frame[..4].copy_from_slice(&(size as u32).to_le_bytes());
	Ok(frame)
}

pub(crate) async fn send(stream: &mut (impl AsyncWrite + Unpin), value: &impl Serialize) -> Result<()> {
	write_whole(stream, &frame(value, FRAME)?).await
}

/// Write a slice of at most about a frame whole within `IDLE`, so a stalled peer cannot hold it longer.
pub(crate) async fn write_whole(stream: &mut (impl AsyncWrite + Unpin), bytes: &[u8]) -> Result<()> {
	debug_assert!(bytes.len() <= 4 + REPLY_FRAME);
	timeout(IDLE, stream.write_all(bytes)).await.map_err(|_| idle())??;
	Ok(())
}

/// Read a slice of at most a frame whole within `IDLE`.
pub(crate) async fn read_whole(stream: &mut (impl AsyncRead + Unpin), bytes: &mut [u8]) -> Result<()> {
	debug_assert!(bytes.len() <= FRAME);
	timeout(IDLE, stream.read_exact(bytes)).await.map_err(|_| idle())??;
	Ok(())
}

pub(crate) async fn receive<T: DeserializeOwned>(stream: &mut (impl AsyncRead + Unpin)) -> Result<T> {
	Ok(receive_buffered(stream, None, None).await?.0)
}

pub(crate) async fn receive_started<T: DeserializeOwned>(
	stream: &mut (impl AsyncRead + Unpin),
	first: u8,
) -> Result<T> {
	Ok(receive_buffered(stream, Some(first), None).await?.0)
}

/// Read one whole message within `IDLE` of its call, or of `first`, its already-read first byte. A body
/// over `SMALL` first takes one of `buffers`' permits, waiting at most `QUEUE`, and returns it to cover
/// the message and what it parses into. Without a permit, the body is read and discarded, so the peer
/// gets `Busy` as a reply rather than a broken pipe.
pub(crate) async fn receive_buffered<T: DeserializeOwned>(
	stream: &mut (impl AsyncRead + Unpin),
	first: Option<u8>,
	buffers: Option<&Arc<Semaphore>>,
) -> Result<(T, Option<OwnedSemaphorePermit>)> {
	let message = async {
		let mut header = [0; 4];
		let start = match first {
			Some(first) => {
				header[0] = first;
				1
			}
			None => 0,
		};
		stream.read_exact(&mut header[start..]).await?;
		let size = u32::from_le_bytes(header) as usize;
		// Only daemon-side reads take socket buffer permits. Keep offers at the original limit.
		let limit = if buffers.is_some() { FRAME } else { REPLY_FRAME };
		if size > limit {
			return Err(Error::Invalid("cache message exceeds frame limit"));
		}
		let permit = match buffers.filter(|_| size > SMALL) {
			Some(buffers) => match timeout(QUEUE, buffers.clone().acquire_owned()).await {
				Ok(permit) => Some(permit.map_err(|_| Error::Corrupt("socket buffers closed"))?),
				Err(_) => {
					let discarded =
						tokio::io::copy(&mut (&mut *stream).take(size as u64), &mut tokio::io::sink()).await?;
					if discarded != size as u64 {
						return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
					}
					return Err(Error::Busy);
				}
			},
			None => None,
		};
		let mut bytes = vec![0; size];
		stream.read_exact(&mut bytes).await?;
		Ok((serde_json::from_slice(&bytes)?, permit))
	};
	timeout(IDLE, message).await.map_err(|_| idle())?
}

pub(crate) async fn reply(stream: &mut (impl AsyncRead + Unpin)) -> Result<Reply> {
	let reply = receive(stream).await?;
	failure(reply)
}

/// Turn the daemon's failure replies into typed errors.
pub(crate) fn failure(reply: Reply) -> Result<Reply> {
	match reply {
		Reply::Refused(reason) => Err(Error::Refused(reason)),
		Reply::Busy => Err(Error::Busy),
		Reply::Corrupt => Err(Error::Corrupt(
			"cache daemon found a damaged blob and invalidated its actions",
		)),
		reply => Ok(reply),
	}
}

pub(crate) fn idle() -> io::Error {
	io::Error::new(io::ErrorKind::TimedOut, "cache IPC made no progress")
}
