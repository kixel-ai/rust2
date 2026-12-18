//! Encoded video chunks and tightly packed video frames.
use crate::output::{Output, Sink, fail};
use crate::{ChunkType, Duration, Error, Timestamp};
use bytes::Bytes;
use kio::Queue;
mod h264;

#[cfg(all(target_family = "wasm", target_os = "unknown"))]
#[path = "video/browser.rs"]
mod backend;
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
#[path = "video/native.rs"]
mod backend;

/// One encoded video chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chunk {
	/// Decode dependency.
	pub kind: ChunkType,
	/// Presentation time.
	pub timestamp: Timestamp,
	/// Presentation interval, when known.
	pub duration: Option<Duration>,
	/// Encoded bytes.
	pub data: Bytes,
}

/// Pixel organization in plane order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
	I420,
	Nv12,
	Rgba,
	Bgra,
}

/// Dimensions in pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Size {
	/// Pixels across.
	pub width: u32,
	/// Rows.
	pub height: u32,
}

/// Visible region in coded pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
	/// Left edge.
	pub x: u32,
	/// Top edge.
	pub y: u32,
	/// Visible dimensions.
	pub size: Size,
}

/// A plane in a copied buffer, in bytes relative to the destination slice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plane {
	/// Start of the first row.
	pub offset: u32,
	/// Distance between rows.
	pub stride: u32,
}

/// Description of tightly packed, visible input planes.
#[derive(Clone, Copy, Debug)]
pub struct FrameInit {
	/// Input pixel format.
	pub format: Format,
	/// Visible dimensions before chroma alignment.
	pub size: Size,
	/// Presentation time.
	pub timestamp: Timestamp,
	/// Presentation interval, when known.
	pub duration: Option<Duration>,
}

/// An owned frame. Clones remain usable independently.
/// Browser frames must stay on the thread that owns the WebCodecs object.
#[derive(Clone)]
pub struct Frame {
	storage: backend::Storage,
}

impl Frame {
	/// Copy tightly packed planes, rounding chroma dimensions up to whole samples.
	/// Trailing bytes are ignored. Repack padded rows before construction.
	/// Browsers may reject dimensions beyond their implementation limits.
	pub fn new(init: FrameInit, data: &[u8]) -> Result<Self, Error> {
		let Size { width, height } = init.size;
		if width == 0 || height == 0 {
			return Err(Error::Range);
		}
		let pixels = width.checked_mul(height).ok_or(Error::Range)?;
		let len = match init.format {
			Format::I420 | Format::Nv12 => {
				let samples = width.div_ceil(2) * height.div_ceil(2);
				pixels.checked_add(samples.checked_mul(2).ok_or(Error::Range)?)
			}
			Format::Rgba | Format::Bgra => pixels.checked_mul(4),
		}
		.ok_or(Error::Range)?;
		let data = data.get(..len as usize).ok_or(Error::Range)?;
		Ok(Self {
			storage: backend::Storage::new(init, data)?,
		})
	}

	/// Dimensions of the backing image, including backend-specific padding.
	/// Native decoding uses the SPS dimensions. Browsers can allocate extra rows.
	/// Use visible_rect for the image copied by copy_to.
	pub fn coded_size(&self) -> Size {
		self.storage.size()
	}

	/// Region copied by copy_to.
	pub fn visible_rect(&self) -> Rect {
		self.storage.visible_rect()
	}
	/// Pixel organization of the copied planes.
	pub fn format(&self) -> Format {
		self.storage.format()
	}

	/// Presentation time.
	pub fn timestamp(&self) -> Timestamp {
		self.storage.timestamp()
	}

	/// Presentation interval, when known.
	pub fn duration(&self) -> Option<Duration> {
		self.storage.duration()
	}

	/// Required destination length in bytes.
	pub fn allocation_size(&self) -> usize {
		self.storage.len()
	}

	/// Copy the visible planes, leaving a short destination untouched.
	pub async fn copy_to(&self, dst: &mut [u8]) -> Result<Vec<Plane>, Error> {
		let dst = dst.get_mut(..self.allocation_size()).ok_or(Error::Range)?;
		self.storage.copy_to(dst).await
	}
}
/// Video codec identifier, including the three bytes of an AVC codec string.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
	H264 { profile: u8, constraints: u8, level: u8 },
}

impl std::fmt::Display for Codec {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let Self::H264 {
			profile,
			constraints,
			level,
		} = self;
		write!(f, "avc1.{profile:02x}{constraints:02x}{level:02x}")
	}
}

impl std::str::FromStr for Codec {
	type Err = Error;
	fn from_str(s: &str) -> Result<Self, Error> {
		let bytes = s.as_bytes();
		if bytes.len() != 11 || !bytes.starts_with(b"avc1.") {
			return Err(Error::NotSupported);
		}
		let digit = |b: u8| match b {
			b'0'..=b'9' => Ok(b - b'0'),
			b'a'..=b'f' => Ok(b - b'a' + 10),
			b'A'..=b'F' => Ok(b - b'A' + 10),
			_ => Err(Error::NotSupported),
		};
		let byte = |i: usize| -> Result<u8, Error> { Ok(digit(bytes[i])? * 16 + digit(bytes[i + 1])?) };
		Ok(Self::H264 {
			profile: byte(5)?,
			constraints: byte(7)?,
			level: byte(9)?,
		})
	}
}

/// H.264 access unit configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecoderConfig {
	/// Stream profile, constraints and level.
	pub codec: Codec,
	/// AVCDecoderConfigurationRecord for length-prefixed input, absent for Annex B.
	pub description: Option<Bytes>,
}
impl DecoderConfig {
	/// Check framing, representable profiles and runtime availability.
	pub async fn is_supported(&self) -> bool {
		let Ok((_, params)) = self.parameters() else {
			return false;
		};
		backend::supported(self, &params).await
	}
	fn parameters(&self) -> Result<(Option<usize>, Vec<&[u8]>), Error> {
		let Codec::H264 { profile, .. } = self.codec;
		if !matches!(profile, 66 | 77 | 100) {
			return Err(Error::NotSupported);
		}
		h264::config(self).map_err(|_| Error::NotSupported)
	}
	/// Open the decoder and its single output reader.
	pub async fn build(&self) -> Result<(Decoder, Decoded), Error> {
		let (length, params) = self.parameters()?;
		let queue = Queue::new();
		let inner = backend::Decoder::new(self, queue.clone(), &params).await?;
		Ok((
			Decoder {
				inner,
				queue: queue.clone(),
				length,
				needs_key: true,
			},
			Output(queue),
		))
	}
}
/// Pictures in presentation order, then any terminal failure once, then EOF.
pub type Decoded = Output<Frame>;

/// Dropping cancels pending decoding and closes the reader after published results.
pub struct Decoder {
	inner: backend::Decoder,
	queue: Sink<Frame>,
	length: Option<usize>,
	needs_key: bool,
}
impl Decoder {
	/// Submit one access unit. Invalid framing or a missing key is recoverable.
	/// Terminal codec failures reach the reader. Native decoding also returns them
	/// here, while WebCodecs may detect them asynchronously or conceal damage.
	pub fn decode(&mut self, chunk: &Chunk) -> Result<(), Error> {
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		if self.needs_key && chunk.kind != ChunkType::Key {
			return Err(Error::Data);
		}
		let units = h264::units(chunk, self.length)?;
		self.inner.decode(chunk, &units).map_err(|e| fail(&self.queue, e))?;
		self.needs_key = false;
		Ok(())
	}
	/// Publish all pending frames. The next input must be a key frame.
	pub async fn flush(&mut self) -> Result<(), Error> {
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		self.needs_key = true;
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

#[cfg(all(test, not(all(target_family = "wasm", target_os = "unknown"))))]
mod test;

/// H.264 encoding parameters.
#[derive(Clone, Copy, Debug)]
pub struct EncoderConfig {
	/// Requested profile and maximum level. The output reports the actual codec.
	pub codec: Codec,
	/// Visible dimensions in pixels.
	pub size: Size,
	/// Frames per second as a numerator and denominator.
	pub fps: (u32, u32),
	/// Variable-rate target in bits per second, or the encoder default.
	pub bitrate: Option<u32>,
}

impl EncoderConfig {
	/// Check the configuration against the platform encoder.
	pub async fn is_supported(&self) -> bool {
		self.size.width != 0
			&& self.size.height != 0
			&& self.fps.0 != 0
			&& self.fps.1 != 0
			&& self.bitrate != Some(0)
			&& backend::encoder_supported(self).await
	}

	/// Open the encoder and its single output reader.
	pub async fn build(&self) -> Result<(Encoder, Encoded), Error> {
		if !self.is_supported().await {
			return Err(Error::NotSupported);
		}
		let queue = Queue::new();
		let inner = backend::Encoder::new(self, queue.clone())?;
		Ok((
			Encoder {
				inner,
				queue: queue.clone(),
				size: self.size,
			},
			Output(queue),
		))
	}
}

/// One AVC access unit with any change to the decoder configuration.
pub struct Packet {
	/// Present on the first output and whenever the configuration changes.
	pub config: Option<DecoderConfig>,
	/// Length-prefixed H.264 data.
	pub chunk: Chunk,
}

/// Encoded access units, then any terminal failure once, then EOF.
pub type Encoded = Output<Packet>;

/// Dropping the encoder cancels outstanding work.
pub struct Encoder {
	inner: backend::Encoder,
	queue: Sink<Packet>,
	size: Size,
}

impl Encoder {
	/// Submit one frame, optionally requesting a key frame. A size mismatch is terminal.
	pub fn encode(&mut self, frame: &Frame, key: bool) -> Result<(), Error> {
		if self.queue.is_closed() {
			return Err(Error::InvalidState);
		}
		if frame.visible_rect().size != self.size {
			return Err(fail(&self.queue, Error::Data));
		}
		self.inner.encode(frame, key).map_err(|e| fail(&self.queue, e))
	}

	/// Publish pending chunks and finish the stream.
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
