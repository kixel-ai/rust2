//! Synchronous streaming DEFLATE with optional zlib framing.
//! Only the first `Step::produced` output bytes are specified. Even a failed
//! operation can advance the stream's input and output totals.
#![forbid(unsafe_code)]
#![cfg_attr(
	not(test),
	deny(
		clippy::unwrap_used,
		clippy::expect_used,
		clippy::panic,
		clippy::indexing_slicing,
		clippy::arithmetic_side_effects,
		clippy::await_holding_lock
	)
)]

#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
extern crate alloc;
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
#[path = "native.rs"]
mod backend;
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
#[path = "web/mod.rs"]
mod backend;

/// Stream framing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Format {
	/// Bare DEFLATE.
	Raw,
	/// DEFLATE with a zlib header and Adler-32 trailer.
	Zlib,
}

/// Invalid configuration or a failed stream operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
	/// Level or window size outside the supported range.
	Range,
	/// Malformed compressed data.
	Data,
	/// Invalid stream state.
	Stream,
	/// The stream requires a preset dictionary with this Adler-32.
	NeedsDictionary(u32),
}
impl std::fmt::Display for Error {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{self:?}")
	}
}
impl std::error::Error for Error {}

/// Compression effort from 0 to 9.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level(u8);
impl Level {
	/// Store without compression.
	pub const NONE: Self = Self(0);
	/// Fastest compression.
	pub const FAST: Self = Self(1);
	/// Default compression effort.
	pub const DEFAULT: Self = Self(6);
	/// Highest compression effort.
	pub const BEST: Self = Self(9);
	/// Validate a compression level.
	pub fn new(value: u8) -> Result<Self, Error> {
		if value <= 9 { Ok(Self(value)) } else { Err(Error::Range) }
	}
}

/// Base-two logarithm of the window size in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowBits(u8);
impl WindowBits {
	/// A 32 KiB window.
	pub const DEFAULT: Self = Self(15);
	/// Validate a window size from 9 to 15 bits.
	pub fn new(value: u8) -> Result<Self, Error> {
		if (9..=15).contains(&value) {
			Ok(Self(value))
		} else {
			Err(Error::Range)
		}
	}
	fn signed(self, format: Format) -> i32 {
		match format {
			Format::Raw => i32::from(self.0).wrapping_neg(),
			Format::Zlib => i32::from(self.0),
		}
	}
}

/// How much pending compressed data to emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressFlush {
	/// Let the encoder buffer data.
	None,
	/// Make input decodable without byte alignment.
	Partial,
	/// Make input decodable and align to a byte.
	Sync,
	/// Sync and discard compression history.
	Full,
	/// Complete the stream.
	Finish,
}
/// How to drain the decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecompressFlush {
	/// Decode available input.
	None,
	/// Flush pending output.
	Sync = 2,
	/// Expect the complete stream.
	Finish = 4,
}
/// Outcome of a stream operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
	/// Continue processing.
	Ok,
	/// More input or output space is needed.
	BufError,
	/// The stream is complete.
	StreamEnd,
}
/// Progress in one call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
	/// Stream state after this call.
	pub status: Status,
	/// Input bytes read.
	pub consumed: usize,
	/// Output bytes written.
	pub produced: usize,
}
#[derive(Default)]
struct Totals {
	input: u64,
	output: u64,
}
impl Totals {
	fn record(&mut self, (code, [consumed, produced, dict]): (i32, [u32; 3])) -> Result<Step, Error> {
		self.input = self.input.wrapping_add(u64::from(consumed));
		self.output = self.output.wrapping_add(u64::from(produced));
		let status = match code {
			0 => Status::Ok,
			1 => Status::StreamEnd,
			-5 => Status::BufError,
			2 => return Err(Error::NeedsDictionary(dict)),
			-3 => return Err(Error::Data),
			_ => return Err(Error::Stream),
		};
		Ok(Step {
			status,
			consumed: consumed as usize,
			produced: produced as usize,
		})
	}
}

/// Encoder settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderConfig {
	/// Stream framing.
	pub format: Format,
	/// History window.
	pub window_bits: WindowBits,
	/// Compression effort.
	pub level: Level,
}
impl EncoderConfig {
	/// Use the defaults for this format.
	pub fn new(format: Format) -> Self {
		Self {
			format,
			window_bits: WindowBits::DEFAULT,
			level: Level::DEFAULT,
		}
	}
	/// Set the history window.
	pub fn window_bits(mut self, bits: WindowBits) -> Self {
		self.window_bits = bits;
		self
	}
	/// Set compression effort.
	pub fn level(mut self, level: Level) -> Self {
		self.level = level;
		self
	}
}
/// Streaming compressor.
pub struct Encoder {
	stream: backend::Encoder,
	totals: Totals,
}
impl Encoder {
	/// Start a fresh stream.
	pub fn new(config: EncoderConfig) -> Self {
		let bits = config.window_bits.signed(config.format);
		Self {
			stream: backend::Encoder::new(i32::from(config.level.0), bits),
			totals: Totals::default(),
		}
	}
	/// Process input into the supplied output buffer.
	pub fn compress(&mut self, input: &[u8], output: &mut [u8], flush: CompressFlush) -> Result<Step, Error> {
		self.totals.record(self.stream.step(input, output, flush as i32))
	}
	/// Discard history and totals, keeping the configuration.
	pub fn reset(&mut self) {
		self.stream.reset();
		self.totals = Totals::default()
	}
	/// Bytes consumed since creation or reset.
	pub fn total_in(&self) -> u64 {
		self.totals.input
	}
	/// Bytes produced since creation or reset.
	pub fn total_out(&self) -> u64 {
		self.totals.output
	}
}

/// Decoder settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecoderConfig {
	/// Stream framing.
	pub format: Format,
	/// History window.
	pub window_bits: WindowBits,
}
impl DecoderConfig {
	/// Use the defaults for this format.
	pub fn new(format: Format) -> Self {
		Self {
			format,
			window_bits: WindowBits::DEFAULT,
		}
	}
	/// Set the history window.
	pub fn window_bits(mut self, bits: WindowBits) -> Self {
		self.window_bits = bits;
		self
	}
}
/// Streaming decompressor.
pub struct Decoder {
	stream: backend::Decoder,
	totals: Totals,
	bits: i32,
}
impl Decoder {
	/// Start a fresh stream.
	pub fn new(config: DecoderConfig) -> Self {
		let bits = config.window_bits.signed(config.format);
		Self {
			stream: backend::Decoder::new(bits),
			totals: Totals::default(),
			bits,
		}
	}
	/// Process input into the supplied output buffer.
	pub fn decompress(&mut self, input: &[u8], output: &mut [u8], flush: DecompressFlush) -> Result<Step, Error> {
		self.totals.record(self.stream.step(input, output, flush as i32))
	}
	/// Discard history and totals, keeping the configuration.
	pub fn reset(&mut self) {
		self.stream.reset(self.bits);
		self.totals = Totals::default()
	}
	/// Bytes consumed since creation or reset.
	pub fn total_in(&self) -> u64 {
		self.totals.input
	}
	/// Bytes produced since creation or reset.
	pub fn total_out(&self) -> u64 {
		self.totals.output
	}
}
