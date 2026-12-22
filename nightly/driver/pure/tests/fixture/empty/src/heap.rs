#[cfg(feature = "allocator")]
use allocator as _;

pub fn release(bytes: Vec<u8>) {
	drop(bytes);
}

pub fn boxed(byte: u8) -> Box<u8> {
	Box::new(byte)
}

pub fn try_reserve(bytes: &mut Vec<u8>, text: &mut String, n: usize) -> bool {
	bytes.try_reserve(n).is_ok() && text.try_reserve_exact(n).is_ok()
}

/// LLVM proves the slice, and must know the drop frees without panicking.
pub fn guarded(bytes: Vec<u8>) -> u8 {
	if bytes.len() >= 4 { bytes[..4][3] } else { 0 }
}

#[cfg(feature = "growth")]
pub fn reserve(bytes: &mut Vec<u8>, n: usize) {
	bytes.reserve(n);
}

#[cfg(feature = "growth")]
pub fn push(bytes: &mut Vec<u8>) {
	bytes.push(1);
}
