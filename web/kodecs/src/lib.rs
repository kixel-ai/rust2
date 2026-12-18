//! Microsecond media types shared by native Rust and browser WebCodecs.
#![forbid(unsafe_code)]

pub mod audio;
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
mod browser;
mod output;
pub mod video;

/// A media operation's failure kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
	NotSupported,
	InvalidState,
	Data,
	Range,
	Quota,
}

impl std::fmt::Display for Error {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{self:?}")
	}
}
impl std::error::Error for Error {}

const MAX: i64 = (1 << 53) - 1;

/// A signed presentation time in whole microseconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Timestamp(i64);

impl Timestamp {
	/// Reject values outside JavaScript's safe integer range.
	pub fn from_micros(us: i64) -> Result<Self, Error> {
		if !(-MAX..=MAX).contains(&us) {
			return Err(Error::Range);
		}
		Ok(Self(us))
	}

	/// The signed microsecond count.
	pub fn as_micros(self) -> i64 {
		self.0
	}
}

/// A nonnegative interval in whole microseconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Duration(u64);

impl Duration {
	/// Reject values outside JavaScript's safe integer range.
	pub fn from_micros(us: u64) -> Result<Self, Error> {
		if us > MAX as u64 {
			return Err(Error::Range);
		}
		Ok(Self(us))
	}

	/// The whole microsecond count.
	pub fn as_micros(self) -> u64 {
		self.0
	}
}

impl TryFrom<std::time::Duration> for Duration {
	type Error = Error;

	fn try_from(value: std::time::Duration) -> Result<Self, Error> {
		if !value.subsec_nanos().is_multiple_of(1000) || value.as_micros() > MAX as u128 {
			return Err(Error::Range);
		}
		Ok(Self(value.as_micros() as u64))
	}
}

/// Whether a chunk can be decoded independently.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChunkType {
	Key,
	Delta,
}
