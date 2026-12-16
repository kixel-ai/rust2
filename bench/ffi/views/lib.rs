//! Small reads so the binding cost stays visible.

/// Handle-free and deliberately not Copy.
pub struct Pair {
	pub x: u32,
	pub y: u32,
}

/// Read one UTF-8 byte.
pub fn text(s: &str) -> u32 {
	s.as_bytes()[0].into()
}

/// Read one byte.
pub fn bytes(s: &[u8]) -> u32 {
	s[0].into()
}

/// Read a record.
pub fn record(p: &Pair) -> u32 {
	p.x + p.y
}

/// Read a primitive slice.
pub fn words(s: &[u32]) -> u32 {
	s[0]
}

/// Read a converted slice.
pub fn pairs(s: &[Pair]) -> u32 {
	record(&s[0])
}
