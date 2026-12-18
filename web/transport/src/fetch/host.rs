//! What the binding's runtime implements of `fetch`, as the host module `rust2-web/fetch@1`
//! of [`host.ts`](../../../../ffi/wasm/runtime/host.ts), versioned apart so a crate built
//! against another version's ABI is refused at export rather than misread.

use rust2_web_host::{JsHandle, JsRef};

use crate::js::Slice;

/// A request header: its name, and its value's bytes, each byte a character of the
/// `ByteString` `Headers` takes.
#[repr(C)]
pub(crate) struct Header<'a> {
	pub(crate) name: Slice<'a>,
	pub(crate) value: Slice<'a>,
}

/// What [`fetch_start`] sends.
#[repr(C)]
pub(crate) struct Request<'a> {
	pub(crate) method: Slice<'a>,
	pub(crate) url: Slice<'a>,
	pub(crate) headers: *const Header<'a>,
	pub(crate) header_count: usize,
	/// None where it is empty.
	pub(crate) body: Slice<'a>,
}

/// What [`fetch_start`] writes.
#[repr(C)]
pub(crate) struct Started {
	/// The promise of the response, or what JavaScript threw.
	pub(crate) value: Option<JsHandle>,
	/// What aborts the request once its token drops.
	pub(crate) abort: Option<JsHandle>,
	/// Which header the browser would leave out.
	pub(crate) header: u32,
}

/// What [`fetch_read`] writes.
#[repr(C)]
pub(crate) struct Read {
	/// Each header as a little-endian u32 count, then each name and value as a little-endian
	/// u32 length and its bytes; none where a value is no `ByteString`, as a runtime that
	/// decodes a header as UTF-8 may hand JavaScript.
	pub(crate) headers: Option<JsHandle>,
	/// The whole body.
	pub(crate) body: Option<JsHandle>,
}

// host.ts reads and writes these at the offsets a 32-bit module lays them out at.
#[cfg(target_pointer_width = "32")]
const _: () = {
	use std::mem::{offset_of, size_of};
	assert!(offset_of!(Header<'_>, value) == 8 && size_of::<Header<'_>>() == 16);
	assert!(offset_of!(Request<'_>, url) == 8);
	assert!(offset_of!(Request<'_>, headers) == 16);
	assert!(offset_of!(Request<'_>, header_count) == 20);
	assert!(offset_of!(Request<'_>, body) == 24);
	assert!(offset_of!(Started, abort) == 4);
	assert!(offset_of!(Started, header) == 8);
	assert!(offset_of!(Read, body) == 4);
};

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rust2-web/fetch@1")]
unsafe extern "C" {
	/// `fetch(new Request(url, init))`, with an `AbortController`'s signal. 0 with a promise
	/// of the response read whole at `value`, which never reports itself unhandled, and the
	/// controller's record at `abort`, whose token's drop or the module's unload aborts it; 1
	/// with what `new Request()` threw at `value`; 2 where the runtime has no `fetch`; or 3
	/// with the index of a header the request would leave out at `header`.
	pub(crate) fn fetch_start(request: &Request<'_>, out: &mut Started) -> u32;
	/// A response the promise [`fetch_start`] returned resolved with: its status, with its
	/// headers and body at `out`.
	pub(crate) fn fetch_read(response: JsRef<'_>, out: &mut Read) -> u32;
}

/// Off the web no runtime hands out a token, so no response exists to read: these only let a
/// crate sending requests build and link for every target.
#[cfg(not(target_family = "wasm"))]
mod native {
	use super::*;

	pub(crate) unsafe fn fetch_start(_: &Request<'_>, _: &mut Started) -> u32 {
		// No runtime: the same answer a runtime without `fetch` gives.
		2
	}
	pub(crate) unsafe fn fetch_read(_: JsRef<'_>, _: &mut Read) -> u32 {
		unreachable!("a fetched response exists only in a web module")
	}
}

#[cfg(not(target_family = "wasm"))]
pub(crate) use native::*;
