use std::{collections::BTreeSet, io, time::Duration};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::{
	io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
	time::timeout,
};

use crate::{ActionResult, CommitOutcome, Digest, Error, Gc, InputSet, Namespace, Result, Stats, model::FRAME};

pub(crate) const IDLE: Duration = Duration::from_secs(30);
/// The longest a request waits for a shared pool slot before the daemon replies `Busy`.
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

pub(crate) async fn send(stream: &mut (impl AsyncWrite + Unpin), value: &impl Serialize) -> Result<()> {
	let bytes = serde_json::to_vec(value)?;
	if bytes.len() > FRAME {
		return Err(Error::Invalid("cache message exceeds 1 MiB"));
	}
	write_bytes(stream, &(bytes.len() as u32).to_le_bytes()).await?;
	write_bytes(stream, &bytes).await
}

pub(crate) async fn receive<T: DeserializeOwned>(stream: &mut (impl AsyncRead + Unpin)) -> Result<T> {
	let mut first = [0];
	read_bytes(stream, &mut first).await?;
	receive_started(stream, first[0]).await
}

pub(crate) async fn receive_started<T: DeserializeOwned>(
	stream: &mut (impl AsyncRead + Unpin),
	first: u8,
) -> Result<T> {
	let mut header = [first, 0, 0, 0];
	read_bytes(stream, &mut header[1..]).await?;
	let size = u32::from_le_bytes(header) as usize;
	if size > FRAME {
		return Err(Error::Invalid("cache message exceeds 1 MiB"));
	}
	let mut bytes = vec![0; size];
	read_bytes(stream, &mut bytes).await?;
	Ok(serde_json::from_slice(&bytes)?)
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
