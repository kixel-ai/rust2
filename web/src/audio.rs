//! Contiguous 48 kHz Opus streams, mono or stereo, with 20 ms packets.
//! Flush consumes the producer and pads the last packet including encoder delay.
//! Dropping without flushing cancels pending work. Readers drain published values,
//! then any terminal codec error once, then EOF.
use crate::{ChunkType, Duration, Error, Timestamp};
use bytes::Bytes;
use kio::{Queue, Waiter};
use std::task::Poll;

#[cfg(all(target_family = "wasm", target_os = "unknown"))]
#[path = "audio/browser.rs"]
mod backend;
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
#[path = "audio/native.rs"]
mod backend;

const RATE: u32 = 48000;
const FRAME: usize = 960;
const DELAY: usize = 312;
const BITRATE: u32 = 128000;
const INTERVAL: Duration = Duration(20000);

/// An encoded audio packet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chunk {
	/// Decode dependency.
	pub kind: ChunkType,
	/// Packet start.
	pub timestamp: Timestamp,
	/// Packet duration when known.
	pub duration: Option<Duration>,
	/// Raw packet bytes.
	pub data: Bytes,
}

/// Native-endian PCM representation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
	F32,
	F32Planar,
	I16,
	I16Planar,
}

impl Format {
	fn planar(self) -> bool {
		matches!(self, Self::F32Planar | Self::I16Planar)
	}
	fn width(self) -> usize {
		match self {
			Self::F32 | Self::F32Planar => 4,
			Self::I16 | Self::I16Planar => 2,
		}
	}
}

/// Owned PCM. A clone has an independent lifetime.
#[derive(Clone)]
pub struct Data {
	storage: backend::Storage,
	format: Format,
	channels: u8,
	frames: u32,
	timestamp: Timestamp,
}

impl Data {
	/// Copy whole frames at 48 kHz, with planar channels concatenated in order.
	pub fn new(format: Format, channels: u8, timestamp: Timestamp, bytes: &[u8]) -> Result<Self, Error> {
		let stride = format.width() * channels as usize;
		if !(1..=2).contains(&channels)
			|| bytes.is_empty()
			|| !bytes.len().is_multiple_of(stride)
			|| bytes.len() > u32::MAX as usize
		{
			return Err(Error::Range);
		}
		let frames = (bytes.len() / stride) as u32;
		Ok(Self {
			storage: backend::Storage::new(format, channels, timestamp, bytes)?,
			format,
			channels,
			frames,
			timestamp,
		})
	}
	/// First sample time.
	pub fn timestamp(&self) -> Timestamp {
		self.timestamp
	}
	/// Samples per second per channel.
	pub fn sample_rate(&self) -> u32 {
		RATE
	}
	/// Samples per channel.
	pub fn frames(&self) -> u32 {
		self.frames
	}
	/// Channels in each frame.
	pub fn channels(&self) -> u8 {
		self.channels
	}
	/// Layout of the stored samples.
	pub fn format(&self) -> Format {
		self.format
	}
	/// Bytes in one plane.
	pub fn allocation_size(&self) -> usize {
		self.frames as usize
			* self.format.width()
			* if self.format.planar() {
				1
			} else {
				self.channels as usize
			}
	}
	/// Copy one channel for planar formats or plane zero for interleaved formats.
	pub fn copy_to(&self, plane: u8, dst: &mut [u8]) -> Result<(), Error> {
		if plane >= self.channels || (plane != 0 && !self.format.planar()) {
			return Err(Error::Range);
		}
		self.storage
			.copy_to(plane, dst.get_mut(..self.allocation_size()).ok_or(Error::Range)?)
	}
}

/// Supported WebCodecs codec identifiers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Codec {
	Opus,
}

impl Codec {
	/// WebCodecs codec string.
	pub fn as_str(self) -> &'static str {
		match self {
			Self::Opus => "opus",
		}
	}
}
impl std::str::FromStr for Codec {
	type Err = Error;
	fn from_str(s: &str) -> Result<Self, Error> {
		match s {
			"opus" => Ok(Self::Opus),
			_ => Err(Error::NotSupported),
		}
	}
}

/// Encode 48 kHz PCM at 128 kb/s.
#[derive(Clone, Copy, Debug)]
pub struct EncoderConfig {
	/// Compression format.
	pub codec: Codec,
	/// One or two channels.
	pub channels: u8,
}
impl EncoderConfig {
	/// Check runtime support for this profile.
	pub async fn is_supported(&self) -> bool {
		(1..=2).contains(&self.channels) && backend::encoder_supported(self).await
	}
	/// Create a producer and its packet stream.
	pub async fn build(&self) -> Result<(Encoder, Encoded), Error> {
		if !self.is_supported().await {
			return Err(Error::NotSupported);
		}
		let queue = Queue::new();
		let inner = backend::Encoder::new(self, queue.clone())?;
		Ok((
			Encoder {
				inner,
				channels: self.channels,
				queue: queue.clone(),
				start: None,
				frames: 0,
			},
			Output(queue),
		))
	}
}

/// Decode a stream with the encoder's OpusHead.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecoderConfig {
	/// Compression format.
	pub codec: Codec,
	/// One or two channels.
	pub channels: u8,
	/// OpusHead identification header.
	pub description: Bytes,
}
impl DecoderConfig {
	/// Check runtime support and the stream header.
	pub async fn is_supported(&self) -> bool {
		self.valid_header() && backend::decoder_supported(self).await
	}

	// RFC 7845 family zero. The original sample rate is informational.
	fn valid_header(&self) -> bool {
		let h = &self.description;
		(1..=2).contains(&self.channels)
			&& h.len() == 19
			&& &h[..8] == b"OpusHead"
			&& h[8] == 1
			&& h[9] == self.channels
			&& h[18] == 0
	}
	/// Create a producer and its PCM stream.
	pub async fn build(&self) -> Result<(Decoder, Decoded), Error> {
		if !self.is_supported().await {
			return Err(Error::NotSupported);
		}
		let queue = Queue::new();
		let inner = backend::Decoder::new(self, queue.clone())?;
		Ok((
			Decoder {
				inner,
				queue: queue.clone(),
				next: None,
			},
			Output(queue),
		))
	}
}

/// A codec's single output reader.
pub struct Output<T>(Queue<Result<T, Error>>);
/// One encoded packet with the active decoder configuration.
pub struct Packet {
	/// Actual codec header supplied by the encoder.
	pub config: DecoderConfig,
	/// Timed Opus payload.
	pub chunk: Chunk,
}
/// Encoded packets.
pub type Encoded = Output<Packet>;
/// Decoded audio.
pub type Decoded = Output<Data>;

impl<T> Output<T> {
	/// Drain published results before returning EOF.
	pub fn poll_next(&mut self, waiter: &Waiter) -> Poll<Result<Option<T>, Error>> {
		self.0.poll_pop(waiter).map(|item| item.ok().transpose())
	}
	/// Wait for one output, terminal failure or EOF.
	pub async fn next(&mut self) -> Result<Option<T>, Error> {
		kio::wait(|waiter| self.poll_next(waiter)).await
	}
}
impl<T> Drop for Output<T> {
	fn drop(&mut self) {
		self.0.close();
	}
}

type Sink<T> = Queue<Result<T, Error>>;

fn fail<T>(queue: &Sink<T>, error: Error) -> Error {
	let _ = queue.try_push(Err(error));
	queue.close();
	error
}

/// Input side of one contiguous PCM stream.
pub struct Encoder {
	inner: backend::Encoder,
	queue: Sink<Packet>,
	channels: u8,
	start: Option<Timestamp>,
	frames: u64,
}
impl Encoder {
	/// Submit successive frames, timed from the first block in whole microseconds.
	pub fn encode(&mut self, data: &Data) -> Result<(), Error> {
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		let start = self.start.unwrap_or(data.timestamp);
		if data.channels != self.channels || data.timestamp.0 != start.0 + (self.frames * 1000 / 48) as i64 {
			return Err(Error::Data);
		}
		let frames = self.frames + u64::from(data.frames);
		let last = (frames + DELAY as u64 - 1) / FRAME as u64;
		Timestamp::from_micros(start.0 + (last * INTERVAL.0) as i64)?;
		self.inner.encode(data).map_err(|e| fail(&self.queue, e))?;
		self.start = Some(start);
		self.frames = frames;
		Ok(())
	}
	/// Finish the stream, padding to a whole packet after encoder delay.
	pub async fn flush(mut self) -> Result<(), Error> {
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		self.inner.flush().await.map_err(|e| fail(&self.queue, e))?;
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		Ok(())
	}
}
impl Drop for Encoder {
	fn drop(&mut self) {
		self.queue.close();
	}
}

/// Input side of one contiguous packet stream.
pub struct Decoder {
	inner: backend::Decoder,
	queue: Sink<Data>,
	next: Option<i64>,
}
impl Decoder {
	/// Submit a single 20 ms Opus frame. Empty packets would request loss concealment.
	pub fn decode(&mut self, chunk: &Chunk) -> Result<(), Error> {
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		let toc = *chunk.data.first().ok_or(Error::Data)?;
		// RFC 6716 section 3.1: code zero, one 20 ms frame.
		if chunk.kind != ChunkType::Key
			|| chunk.data.len() > 1276
			|| toc & 3 != 0
			|| !matches!(toc >> 3, 1 | 5 | 9 | 13 | 15 | 19 | 23 | 27 | 31)
			|| chunk.duration.is_some_and(|d| d != INTERVAL)
			|| self.next.is_some_and(|t| t != chunk.timestamp.0)
		{
			return Err(Error::Data);
		}
		self.inner.decode(chunk).map_err(|e| fail(&self.queue, e))?;
		self.next = Some(chunk.timestamp.0 + INTERVAL.0 as i64);
		Ok(())
	}
	/// Finish decoding, keeping any terminal padding.
	pub async fn flush(mut self) -> Result<(), Error> {
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		self.inner.flush().await.map_err(|e| fail(&self.queue, e))?;
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		Ok(())
	}
}
impl Drop for Decoder {
	fn drop(&mut self) {
		self.queue.close();
	}
}

#[cfg(test)]
mod test;
