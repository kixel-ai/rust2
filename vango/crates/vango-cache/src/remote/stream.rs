//! Bodies streamed between async HTTP and blocking file and codec work. Each holds a few 64 KiB chunks,
//! and fails only once its peer moves no bytes for `IDLE`, never at a wall-clock deadline.

use std::{
	io::{self, Read, Write},
	pin::Pin,
	sync::{Arc, Mutex},
	task::{Context, Poll},
	time::Duration,
};

use bytes::Bytes;
use http_body::{Body, Frame, SizeHint};
use tokio::{
	runtime::Handle,
	sync::mpsc,
	task::spawn_blocking,
	time::{Instant, sleep_until},
};

/// The longest a transfer may move no bytes.
pub(crate) const IDLE: Duration = Duration::from_secs(10);
const CHUNK: usize = 64 * 1024;
/// Chunks buffered between a body and its blocking end.
const DEPTH: usize = 4;

type Chunk = io::Result<Bytes>;

/// When a transfer last moved bytes.
#[derive(Clone)]
pub(crate) struct Progress(Arc<Mutex<Instant>>);

impl Progress {
	pub fn new() -> Self {
		Self(Arc::new(Mutex::new(Instant::now())))
	}

	pub fn tick(&self) {
		*self.0.lock().expect("progress lock poisoned") = Instant::now();
	}

	fn last(&self) -> Instant {
		*self.0.lock().expect("progress lock poisoned")
	}

	/// Run `work` to completion, failing once it has moved no bytes for `IDLE`, however long it runs.
	pub async fn guard<T>(&self, work: impl Future<Output = T>) -> io::Result<T> {
		tokio::pin!(work);
		loop {
			let deadline = self.last() + IDLE;
			tokio::select! {
				biased;
				output = &mut work => return Ok(output),
				_ = sleep_until(deadline) => {
					if self.last() + IDLE <= Instant::now() {
						return Err(stalled());
					}
				}
			}
		}
	}
}

pub(crate) fn stalled() -> io::Error {
	io::Error::new(io::ErrorKind::TimedOut, "remote transfer made no progress")
}

/// A body fed by a bounded channel. An error in the channel aborts the body rather than ending it.
pub(crate) struct ChannelBody {
	chunks: mpsc::Receiver<Chunk>,
	size: Option<u64>,
	/// Ticks as the body's reader takes each chunk.
	progress: Progress,
}

impl ChannelBody {
	/// A body holding `bytes` whole.
	pub fn full(bytes: impl Into<Bytes>) -> Self {
		let bytes = bytes.into();
		let (sender, chunks) = mpsc::channel(1);
		let size = bytes.len() as u64;
		if size > 0 {
			sender.try_send(Ok(bytes)).expect("a new channel has room");
		}
		Self {
			chunks,
			size: Some(size),
			progress: Progress::new(),
		}
	}

	/// When the body's reader last took a chunk.
	pub fn progress(&self) -> Progress {
		self.progress.clone()
	}
}

impl Body for ChannelBody {
	type Data = Bytes;
	type Error = io::Error;

	fn poll_frame(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<io::Result<Frame<Bytes>>>> {
		let chunk = self.chunks.poll_recv(cx);
		if let Poll::Ready(Some(Ok(_))) = chunk {
			self.progress.tick();
		}
		chunk.map(|chunk| chunk.map(|chunk| chunk.map(Frame::data)))
	}

	fn size_hint(&self) -> SizeHint {
		self.size.map_or_else(SizeHint::default, SizeHint::with_exact)
	}
}

/// A blocking writer whose bytes become a `ChannelBody` in 64 KiB chunks.
pub(crate) struct ChannelWriter {
	sender: mpsc::Sender<Chunk>,
	buffer: Vec<u8>,
	runtime: Handle,
	progress: Progress,
}

impl ChannelWriter {
	fn send(&mut self, chunk: Chunk) -> io::Result<()> {
		let sender = &self.sender;
		let sent = self.runtime.block_on(self.progress.guard(sender.send(chunk)))?;
		sent.map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?;
		self.progress.tick();
		Ok(())
	}

	fn send_buffer(&mut self) -> io::Result<()> {
		if self.buffer.is_empty() {
			return Ok(());
		}
		let chunk = Bytes::from(std::mem::replace(&mut self.buffer, Vec::with_capacity(CHUNK)));
		self.send(Ok(chunk))
	}
}

impl Write for ChannelWriter {
	fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
		let count = bytes.len().min(CHUNK - self.buffer.len());
		self.buffer.extend_from_slice(&bytes[..count]);
		if self.buffer.len() == CHUNK {
			self.send_buffer()?;
		}
		Ok(count)
	}

	fn flush(&mut self) -> io::Result<()> {
		self.send_buffer()
	}
}

/// Stream what `write` writes on a blocking thread as a body of `size` bytes, if known. A failure, or the
/// reader stalling for `IDLE`, aborts the body.
pub(crate) fn produce(
	size: Option<u64>,
	write: impl FnOnce(&mut ChannelWriter) -> io::Result<()> + Send + 'static,
) -> ChannelBody {
	let (sender, chunks) = mpsc::channel(DEPTH);
	let runtime = Handle::current();
	let progress = Progress::new();
	let body = ChannelBody {
		chunks,
		size,
		progress: progress.clone(),
	};
	spawn_blocking(move || {
		let mut writer = ChannelWriter {
			sender,
			buffer: Vec::with_capacity(CHUNK),
			runtime,
			progress,
		};
		if let Err(error) = write(&mut writer).and_then(|()| writer.flush()) {
			// A reader that is gone or stalled has failed already.
			let _ = writer.sender.try_send(Err(error));
		}
	});
	body
}

/// A blocking reader over a body an async feeder delivers.
pub(crate) struct ChannelReader {
	chunks: mpsc::Receiver<Chunk>,
	chunk: Bytes,
}

impl Read for ChannelReader {
	fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
		while self.chunk.is_empty() {
			match self.chunks.blocking_recv() {
				Some(chunk) => self.chunk = chunk?,
				None => return Ok(0),
			}
		}
		let count = buffer.len().min(self.chunk.len());
		buffer[..count].copy_from_slice(&self.chunk.split_to(count));
		Ok(count)
	}
}

/// Split a body into a blocking reader and the future that feeds it. The feeder fails, and the reader
/// sees the failure, once the body moves no bytes for `IDLE`. Dropping the reader stops the feeder.
pub(crate) fn pipe<B>(body: B) -> (ChannelReader, impl Future<Output = ()> + Send)
where
	B: Body<Data = Bytes> + Send,
	B::Error: std::error::Error + Send + Sync + 'static,
{
	let (sender, chunks) = mpsc::channel(DEPTH);
	let feed = async move {
		let progress = Progress::new();
		let fed = progress
			.guard(async {
				tokio::pin!(body);
				while let Some(frame) = std::future::poll_fn(|cx| body.as_mut().poll_frame(cx)).await {
					let frame = frame.map_err(io::Error::other)?;
					progress.tick();
					if let Ok(data) = frame.into_data()
						&& sender.send(Ok(data)).await.is_err()
					{
						break;
					}
				}
				Ok(())
			})
			.await
			.and_then(|fed| fed);
		if let Err(error) = fed {
			let _ = sender.send(Err(error)).await;
		}
	};
	(
		ChannelReader {
			chunks,
			chunk: Bytes::new(),
		},
		feed,
	)
}

/// Feed a body to blocking `consume`, returning what it returns.
pub(crate) async fn consume<B, T: Send + 'static>(
	body: B,
	consume: impl FnOnce(ChannelReader) -> io::Result<T> + Send + 'static,
) -> io::Result<T>
where
	B: Body<Data = Bytes> + Send,
	B::Error: std::error::Error + Send + Sync + 'static,
{
	let (reader, feed) = pipe(body);
	drive(feed, async { spawn_blocking(move || consume(reader)).await? }).await
}

/// Run `work` while `feed` delivers its input, ending as soon as `work` does, even if it stops reading
/// before the body ends.
pub(crate) async fn drive<T>(feed: impl Future<Output = ()>, work: impl Future<Output = T>) -> T {
	tokio::pin!(feed, work);
	let mut fed = false;
	loop {
		tokio::select! {
			output = &mut work => return output,
			() = &mut feed, if !fed => fed = true,
		}
	}
}

/// A body's compression.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Codec {
	/// Fast enough to never limit a LAN or tailnet link.
	Lz4,
	/// Smaller, for metered WAN and object storage links.
	Zstd,
}

pub(crate) enum Encoder<W: Write> {
	Lz4(lz4_flex::frame::FrameEncoder<W>),
	Zstd(zstd::Encoder<'static, W>),
}

impl Codec {
	pub fn encoder<W: Write>(self, sink: W) -> io::Result<Encoder<W>> {
		Ok(match self {
			Self::Lz4 => Encoder::Lz4(lz4_flex::frame::FrameEncoder::new(sink)),
			Self::Zstd => Encoder::Zstd(zstd::Encoder::new(sink, 3)?),
		})
	}

	pub fn decoder<'a>(self, source: impl Read + Send + 'a) -> io::Result<Box<dyn Read + Send + 'a>> {
		Ok(match self {
			Self::Lz4 => Box::new(lz4_flex::frame::FrameDecoder::new(source)),
			Self::Zstd => Box::new(zstd::Decoder::new(source)?),
		})
	}

	/// The `content-encoding` name.
	pub fn name(self) -> &'static str {
		match self {
			Self::Lz4 => "lz4",
			Self::Zstd => "zstd",
		}
	}
}

impl<W: Write> Encoder<W> {
	/// End the stream, returning the sink.
	pub fn finish(self) -> io::Result<W> {
		match self {
			Self::Lz4(encoder) => encoder.finish().map_err(io::Error::other),
			Self::Zstd(encoder) => encoder.finish(),
		}
	}
}

impl<W: Write> Write for Encoder<W> {
	fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
		match self {
			Self::Lz4(encoder) => encoder.write(bytes),
			Self::Zstd(encoder) => encoder.write(bytes),
		}
	}

	fn flush(&mut self) -> io::Result<()> {
		match self {
			Self::Lz4(encoder) => encoder.flush(),
			Self::Zstd(encoder) => encoder.flush(),
		}
	}
}

/// Require that a decoded stream ends here, so trailing bytes are never ignored.
pub(crate) fn expect_end(source: &mut impl Read) -> io::Result<()> {
	let mut byte = [0];
	if source.read(&mut byte)? != 0 {
		return Err(io::Error::new(
			io::ErrorKind::InvalidData,
			"remote body has trailing bytes",
		));
	}
	Ok(())
}

#[cfg(test)]
mod test;
