//! Expectations that match nothing.

#[cfg_attr(rust_pure, expect(rust_pure::bounds, reason = "no index"))]
pub fn clean(n: u8) -> u8 {
	n
}

/// Only LLVM proves the slice.
#[cfg_attr(rust_pure, expect(rust_pure::slice, reason = "LLVM proves it"))]
pub fn guarded(bytes: &[u8]) -> Option<&[u8]> {
	if bytes.len() >= 4 { Some(&bytes[..4]) } else { None }
}

/// The wrong kind.
#[cfg_attr(rust_pure, expect(rust_pure::overflow, reason = "wrong kind"))]
pub fn wrong(bytes: &[u8]) -> u8 {
	bytes[0]
}

/// No root reaches it, but the expectation asks.
#[expect(dead_code)]
#[cfg_attr(rust_pure, expect(rust_pure::bounds, reason = "met unreached"))]
fn unreached(bytes: &[u8]) -> u8 {
	bytes[0]
}
