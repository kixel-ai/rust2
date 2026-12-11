use std::{collections::BTreeSet, io, time::Duration};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::{
	io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
	time::timeout,
};

use crate::{ActionResult, CommitOutcome, Digest, Error, Gc, InputSet, Namespace, Result, Stats, model::FRAME};

/// The longest one message, or each read or write of streamed output bytes, may take.
pub(crate) const IDLE: Duration = Duration::from_secs(30);
/// The longest store work waits for a shared pool slot before the daemon replies `Busy`.
pub(crate) const QUEUE: Duration = Duration::from_secs(5);
/// The longest a dedup claim stays parked before its waiters compile locally.
pub(crate) const CLAIM: Duration = Duration::from_secs(10 * 60);
pub(crate) const CHUNK: usize = 64 * 1024;

#[derive(Deserialize, Serialize)]
pub(crate) struct Offer {
	pub result: ActionResult,
}

impl Offer {
	pub fn validate(&self) -> Result<u64> {
		let mut names = BTreeSet::new();
		let mut size = 0_u64;
		for output in &self.result.outputs {
			if !names.insert(&output.artifact) {
				return Err(Error::Invalid("duplicate output name"));
			}
			size = size
				.checked_add(output.size)
				.ok_or(Error::Invalid("action size overflow"))?;
		}
		Ok(size)
	}
}

#[derive(Deserialize, Serialize)]
pub(crate) enum Request {
	Status,
	Stats,
	Gc { retain: Option<u64> },
	Get { namespace: Namespace, key: Digest },
	Inputs { namespace: Namespace, invocation: Digest },
	Claim { namespace: Namespace, invocation: Digest },
	Commit { namespace: Namespace, offer: Offer },
}

#[derive(Deserialize, Serialize)]
pub(crate) enum Restore {
	Read { index: usize },
	KeepAlive,
	Finish { used: bool },
}

#[derive(Deserialize, Serialize)]
pub(crate) enum Reply {
	Ready,
	Refused(String),
	Busy,
	Corrupt,
	Stats(Stats),
	Gc(Gc),
	Hit(ActionResult),
	Miss,
	InputSet(InputSet),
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

/// Encode a message behind its little-endian length.
pub(crate) fn frame(value: &impl Serialize) -> Result<Vec<u8>> {
	let mut frame = vec![0; 4];
	serde_json::to_writer(&mut frame, value)?;
	let size = frame.len() - 4;
	if size > FRAME {
		return Err(Error::Invalid("cache message exceeds 1 MiB"));
	}
	frame[..4].copy_from_slice(&(size as u32).to_le_bytes());
	Ok(frame)
}

pub(crate) async fn send(stream: &mut (impl AsyncWrite + Unpin), value: &impl Serialize) -> Result<()> {
	write_whole(stream, &frame(value)?).await
}

/// Write bytes whole within `IDLE`, so a stalled peer cannot hold them longer.
pub(crate) async fn write_whole(stream: &mut (impl AsyncWrite + Unpin), bytes: &[u8]) -> Result<()> {
	timeout(IDLE, stream.write_all(bytes)).await.map_err(|_| idle())??;
	Ok(())
}

pub(crate) async fn receive<T: DeserializeOwned>(stream: &mut (impl AsyncRead + Unpin)) -> Result<T> {
	Ok(receive_charged(stream, None, |_| Ok(())).await?.0)
}

pub(crate) async fn receive_started<T: DeserializeOwned>(
	stream: &mut (impl AsyncRead + Unpin),
	first: u8,
) -> Result<T> {
	Ok(receive_charged(stream, Some(first), |_| Ok(())).await?.0)
}

/// Read one whole message within `IDLE` of its call, or of `first`, its already-read first byte.
/// `charge` reserves the message's size before it is buffered. When it refuses, the body is read and
/// discarded, so the peer gets the refusal as a reply rather than a broken pipe.
pub(crate) async fn receive_charged<T: DeserializeOwned, C>(
	stream: &mut (impl AsyncRead + Unpin),
	first: Option<u8>,
	charge: impl FnOnce(usize) -> Result<C>,
) -> Result<(T, C)> {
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
		if size > FRAME {
			return Err(Error::Invalid("cache message exceeds 1 MiB"));
		}
		let held = match charge(size) {
			Ok(held) => held,
			Err(error) => {
				let discarded = tokio::io::copy(&mut (&mut *stream).take(size as u64), &mut tokio::io::sink()).await?;
				if discarded != size as u64 {
					return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
				}
				return Err(error);
			}
		};
		let mut bytes = vec![0; size];
		stream.read_exact(&mut bytes).await?;
		Ok((serde_json::from_slice(&bytes)?, held))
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

pub(crate) async fn read_bytes(stream: &mut (impl AsyncRead + Unpin), mut bytes: &mut [u8]) -> Result<()> {
	while !bytes.is_empty() {
		let count = timeout(IDLE, stream.read(bytes)).await.map_err(|_| idle())??;
		if count == 0 {
			return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
		}
		bytes = &mut bytes[count..];
	}
	Ok(())
}

pub(crate) async fn write_bytes(stream: &mut (impl AsyncWrite + Unpin), mut bytes: &[u8]) -> Result<()> {
	while !bytes.is_empty() {
		let count = timeout(IDLE, stream.write(bytes)).await.map_err(|_| idle())??;
		if count == 0 {
			return Err(io::Error::from(io::ErrorKind::WriteZero).into());
		}
		bytes = &bytes[count..];
	}
	Ok(())
}

pub(crate) fn idle() -> io::Error {
	io::Error::new(io::ErrorKind::TimedOut, "cache IPC made no progress")
}
