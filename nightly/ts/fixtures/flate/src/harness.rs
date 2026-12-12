//! The entry point both sides of the differential test run. The first byte picks a case
//! and the rest is its input.

/// What a case runs on the rest of the input, logging into the text.
type Case = fn(&[u8], &mut String);

/// Each case's name and what it runs. The first byte picks one modulo their count, so a
/// case added at the end moves no other.
pub fn cases() -> Vec<(&'static str, Case)> {
	vec![
		("calls::compress", crate::calls::compress),
		("calls::decompress", crate::calls::decompress),
		("calls::roundtrip", crate::calls::roundtrip),
		("frames::group", crate::frames::group),
		("frames::malformed", crate::frames::malformed),
		("frames::upstream", crate::frames::upstream),
		("frames::incompressible", crate::frames::incompressible),
	]
}

/// Run one case.
pub fn run(input: &[u8]) -> Vec<u8> {
	let mut log = String::new();
	let Some((&op, data)) = input.split_first() else {
		return Vec::new();
	};
	let cases = cases();
	let (_, case) = cases[usize::from(op) % cases.len()];
	case(data, &mut log);
	log.into_bytes()
}

/// The first byte that picks the case named `name`, which `caller.ts` targets by.
pub fn op(name: &str) -> u8 {
	match cases().iter().position(|&(n, _)| n == name) {
		Some(i) => i as u8,
		None => panic!("no case {name}"),
	}
}

/// Reads a case's input a byte at a time, as zeros past its end.
pub(crate) struct Script<'a> {
	data: &'a [u8],
}

impl<'a> Script<'a> {
	pub(crate) fn new(data: &'a [u8]) -> Self {
		Self { data }
	}

	/// The next byte, or `None` at the end.
	pub(crate) fn next(&mut self) -> Option<u8> {
		let (&b, rest) = self.data.split_first()?;
		self.data = rest;
		Some(b)
	}

	/// The next byte, or zero past the end.
	pub(crate) fn byte(&mut self) -> u8 {
		self.next().unwrap_or(0)
	}

	/// Up to `n` of the next bytes.
	pub(crate) fn take(&mut self, n: usize) -> &'a [u8] {
		let (taken, rest) = self.data.split_at(n.min(self.data.len()));
		self.data = rest;
		taken
	}
}

/// `bytes` as lowercase hex.
pub(crate) fn hex(log: &mut String, bytes: &[u8]) {
	const DIGITS: &[u8; 16] = b"0123456789abcdef";
	for &b in bytes {
		log.push(char::from(DIGITS[usize::from(b >> 4)]));
		log.push(char::from(DIGITS[usize::from(b & 15)]));
	}
}

/// `len` bytes that compress: text repeated with a twist every `period` bytes.
pub(crate) fn text(len: usize, period: u8) -> Vec<u8> {
	const TEXT: &[u8] = b"Media over QUIC delivers real-time latency at massive scale. ";
	let period = usize::from(period.max(1));
	(0..len)
		.map(|i| match i % period {
			0 => (i / period) as u8,
			_ => TEXT[i % TEXT.len()],
		})
		.collect()
}

/// moq-net's deterministic high-entropy bytes, which barely compress: the upstream
/// reproduction's xorshift.
pub(crate) fn noise(len: usize) -> Vec<u8> {
	let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
	(0..len)
		.map(|_| {
			state ^= state << 13;
			state ^= state >> 7;
			state ^= state << 17;
			(state >> 56) as u8
		})
		.collect()
}
