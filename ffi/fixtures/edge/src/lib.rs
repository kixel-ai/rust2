//! A small API of shapes whose Dart leaves part of the generator's output unused, each of which
//! Dart's analyzer would report once nothing refers to it.

/// An array taken and never returned, so Dart never reads one.
pub fn sum(bytes: [u8; 32]) -> u32 {
	bytes.iter().map(|b| u32::from(*b)).sum()
}

/// An array returned and never taken, so Dart never writes one.
pub fn zeros() -> [u8; 4] {
	[0; 4]
}

/// A record only on one target, whose only items are the checks of its derived `Debug`: the
/// target check is no function's.
#[cfg(target_arch = "wasm32")]
#[derive(Debug)]
pub struct Wasm {
	pub n: u32,
}

/// A record whose fields, methods, and parameters take the names Dart's binding imports its
/// libraries under, which each body calls through.
pub struct Prefixed {
	pub ffi: u32,
	pub typed: Vec<u8>,
	pub convert: String,
	pub std: std::time::Duration,
}

impl Prefixed {
	/// A record of each argument.
	pub fn new(ffi: u32, typed: Vec<u8>, convert: String, std: std::time::Duration) -> Self {
		Self {
			ffi,
			typed,
			convert,
			std,
		}
	}

	/// The record's duration plus `isolate`.
	pub fn dasync(&self, isolate: std::time::Duration) -> std::time::Duration {
		self.std + isolate
	}

	/// The record's bytes, then `typed`, then `dasync` and `ffi`'s bytes.
	pub fn isolate(&self, typed: Vec<u8>, dasync: String, ffi: u32) -> Vec<u8> {
		let mut out = self.typed.clone();
		out.extend(typed);
		out.extend(dasync.bytes());
		out.extend(ffi.to_le_bytes());
		out
	}
}

/// `typed` and `convert`'s bytes, joined.
pub fn ffi(typed: Vec<u8>, convert: String) -> Vec<u8> {
	let mut out = typed;
	out.extend(convert.bytes());
	out
}

/// `std` doubled.
pub fn std(std: std::time::Duration) -> std::time::Duration {
	std * 2
}
