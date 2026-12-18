//! What each Web API here shares: bytes and text crossing as `Uint8Array`s, and what Rust
//! lends a host import for a call.

use std::marker::PhantomData;
use std::task::{Context, Waker};

use bytes::Bytes;
use rust2_web_host::JsHandle;
use rust2_web_streams::{Chunk, Reason};

/// Bytes, or UTF-8, Rust lends a host import for a call: where they are and how many, a
/// word each.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slice<'a> {
	ptr: *const u8,
	len: usize,
	borrow: PhantomData<&'a [u8]>,
}

// host.ts reads a slice as two words.
#[cfg(target_pointer_width = "32")]
const _: () = assert!(std::mem::offset_of!(Slice<'_>, len) == 4 && size_of::<Slice<'_>>() == 8);

impl<'a> Slice<'a> {
	pub(crate) fn new(bytes: &'a [u8]) -> Self {
		Self {
			ptr: bytes.as_ptr(),
			len: bytes.len(),
			borrow: PhantomData,
		}
	}
}

impl<'a> From<&'a str> for Slice<'a> {
	fn from(text: &'a str) -> Self {
		Self::new(text.as_bytes())
	}
}

/// The bytes of a `Uint8Array` a host import returned, copied once.
pub(crate) fn bytes(value: JsHandle) -> Bytes {
	match Bytes::from_chunk(value) {
		Ok(bytes) => bytes,
		Err(_) => unreachable!("a host import returns bytes as a Uint8Array"),
	}
}

/// The text of a `Uint8Array` of the UTF-8 a host import's `TextEncoder` wrote.
pub(crate) fn text(value: JsHandle) -> String {
	String::from_utf8_lossy(&bytes(value)).into_owned()
}

/// A context whose waker does nothing, for a poll that never waits.
pub(crate) fn noop() -> Context<'static> {
	Context::from_waker(Waker::noop())
}

/// The value JavaScript threw or rejected with, and what it says.
pub(crate) fn reason(value: JsHandle) -> Reason {
	use rust2_web_streams::Error;
	match Error::from_reason(value) {
		Error::Type(reason)
		| Error::Abort(reason)
		| Error::Stream { reason, .. }
		| Error::Session(reason)
		| Error::Other(reason) => reason,
		_ => unreachable!("a JavaScript value classifies as a reason"),
	}
}
