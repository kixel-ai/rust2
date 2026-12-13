//! flate2's `Compress` and `Decompress` over zlib-rs, which rust2-ffi exports to WASM for
//! rust2-ts as npm's `@rust2/ts-flate`: a translation that reaches flate2's streams calls
//! these, so it compresses and inflates with the same backend, byte for byte, as the Rust it
//! came from.
//!
//! Each call copies its input and its output buffer in, and out only the buffer's bytes up
//! to the last one the call changed, with the stream's totals: zlib-rs may write past what
//! it reports it produced, which the caller's buffer then holds, as in Rust.

/// The zlib-rs this module runs, as the lockfile beside it pins it: a translation's `load()`
/// refuses one other than the zlib-rs its Rust was built with.
pub fn zlib_rs_version() -> String {
	"0.6.8".into()
}

/// flate2's `FlushCompress`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlushCompress {
	None,
	Partial,
	Sync,
	Full,
	Finish,
}

/// flate2's `FlushDecompress`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlushDecompress {
	None,
	Sync,
	Finish,
}

/// flate2's `Status`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
	Ok,
	BufError,
	StreamEnd,
}

impl From<flate2::Status> for Status {
	fn from(status: flate2::Status) -> Self {
		match status {
			flate2::Status::Ok => Self::Ok,
			flate2::Status::BufError => Self::BufError,
			flate2::Status::StreamEnd => Self::StreamEnd,
		}
	}
}

/// What a call did: its status, the output buffer up to the last byte it changed, and the
/// stream's totals after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
	pub status: Status,
	pub output: Vec<u8>,
	pub total_in: u64,
	pub total_out: u64,
}

/// A failed call: zlib-rs's message, and the checksum of the dictionary a stream needs,
/// with the output buffer up to the last byte it changed and the stream's totals after it. flate2's error is made of these again where it is
/// translated, so it prints as flate2's own does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
	pub message: Option<String>,
	pub needs_dictionary: Option<u32>,
	pub output: Vec<u8>,
	pub total_in: u64,
	pub total_out: u64,
}

/// flate2's `Compress`.
pub struct Compress(flate2::Compress);

impl Compress {
	/// `Compress::new(Compression::new(level), zlib_header)`.
	pub fn new(level: u32, zlib_header: bool) -> Self {
		Self(flate2::Compress::new(flate2::Compression::new(level), zlib_header))
	}

	/// `Compress::reset`.
	pub fn reset(&mut self) {
		self.0.reset();
	}

	/// `Compress::compress` of `input` into `output`, a copy of the caller's buffer.
	pub fn compress(&mut self, input: &[u8], output: &[u8], flush: FlushCompress) -> Result<Step, Failure> {
		let mut buffer = output.to_vec();
		let flush = match flush {
			FlushCompress::None => flate2::FlushCompress::None,
			FlushCompress::Partial => flate2::FlushCompress::Partial,
			FlushCompress::Sync => flate2::FlushCompress::Sync,
			FlushCompress::Full => flate2::FlushCompress::Full,
			FlushCompress::Finish => flate2::FlushCompress::Finish,
		};
		let result = self.0.compress(input, &mut buffer, flush);
		let (total_in, total_out) = (self.0.total_in(), self.0.total_out());
		let output = changed(output, buffer);
		match result {
			Ok(status) => Ok(Step {
				status: status.into(),
				output,
				total_in,
				total_out,
			}),
			Err(error) => Err(Failure {
				message: error.message().map(str::to_owned),
				needs_dictionary: None,
				output,
				total_in,
				total_out,
			}),
		}
	}
}

/// flate2's `Decompress`.
pub struct Decompress(flate2::Decompress);

impl Decompress {
	/// `Decompress::new(zlib_header)`.
	pub fn new(zlib_header: bool) -> Self {
		Self(flate2::Decompress::new(zlib_header))
	}

	/// `Decompress::reset(zlib_header)`.
	pub fn reset(&mut self, zlib_header: bool) {
		self.0.reset(zlib_header);
	}

	/// `Decompress::decompress` of `input` into `output`, a copy of the caller's buffer.
	pub fn decompress(&mut self, input: &[u8], output: &[u8], flush: FlushDecompress) -> Result<Step, Failure> {
		let mut buffer = output.to_vec();
		let flush = match flush {
			FlushDecompress::None => flate2::FlushDecompress::None,
			FlushDecompress::Sync => flate2::FlushDecompress::Sync,
			FlushDecompress::Finish => flate2::FlushDecompress::Finish,
		};
		let result = self.0.decompress(input, &mut buffer, flush);
		let (total_in, total_out) = (self.0.total_in(), self.0.total_out());
		let output = changed(output, buffer);
		match result {
			Ok(status) => Ok(Step {
				status: status.into(),
				output,
				total_in,
				total_out,
			}),
			Err(error) => Err(Failure {
				message: error.message().map(str::to_owned),
				needs_dictionary: error.needs_dictionary(),
				output,
				total_in,
				total_out,
			}),
		}
	}
}

/// `after`, the buffer a call wrote, up to the last byte that differs from `before`, as it
/// was: what the caller's buffer must take, as the call may write past what it produced.
fn changed(before: &[u8], mut after: Vec<u8>) -> Vec<u8> {
	let len = std::iter::zip(before, &after)
		.rposition(|(a, b)| a != b)
		.map_or(0, |i| i + 1);
	after.truncate(len);
	after
}
