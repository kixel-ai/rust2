//! `Uint8Array`s, whose bytes cross into linear memory once, straight into where Rust keeps
//! them.

use rust2_web_host::{JsHandle, JsRef};

use crate::host;

/// The length of `value`, if it is a `Uint8Array`.
pub(crate) fn len(value: JsRef<'_>) -> Option<usize> {
	let mut len = 0;
	// SAFETY: the borrow keeps the token live across the call, and `len` outlives it.
	let is = unsafe { host::bytes_len(value, &mut len) };
	// A u32 always fits a wasm32 usize, and a native one, where no token exists.
	(is != 0).then_some(len as usize)
}

/// Copy `dst.len()` bytes of the `Uint8Array` `value` from `offset`, which it holds.
pub(crate) fn copy(value: JsRef<'_>, offset: usize, dst: &mut [u8]) {
	// SAFETY: the borrow keeps the token live, and `dst` is writable for its length, which
	// the caller checked the array holds past `offset`.
	unsafe { host::bytes_copy(value, offset, dst.as_mut_ptr(), dst.len()) }
}

/// A copy of the `len` bytes of the `Uint8Array` `value` from `offset`, which it holds.
pub(crate) fn copied(value: JsRef<'_>, offset: usize, len: usize) -> Vec<u8> {
	let mut vec = Vec::with_capacity(len);
	// SAFETY: the borrow keeps the token live, and the vector's spare capacity is writable for
	// `len` bytes, each of which the call writes, as the caller checked the array holds them
	// past `offset`, before `set_len` exposes them.
	unsafe {
		host::bytes_copy(value, offset, vec.as_mut_ptr(), len);
		vec.set_len(len);
	}
	vec
}

/// A copy of every byte of `value`, if it is a `Uint8Array`.
pub(crate) fn to_vec(value: JsHandle) -> Option<Vec<u8>> {
	let len = len(value.as_ref())?;
	Some(copied(value.as_ref(), 0, len))
}
