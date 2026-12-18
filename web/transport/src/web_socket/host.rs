//! What the binding's runtime implements of `WebSocket`, as the host module
//! `rust2-web/websocket@1` of [`host.ts`](../../../../ffi/wasm/runtime/host.ts), versioned
//! apart so a crate built against another version's ABI is refused at export rather than
//! misread.
//!
//! A socket is a token of a record of the `WebSocket` and what its events feed: a
//! `ReadableStream` of its messages, and promises of its open and its close. The token's
//! drop, or the module's unload, closes the socket.

use rust2_web_host::{Js, JsHandle, JsRef, Promise, ReadableStream};

use crate::js::Slice;

/// What [`websocket_new`] takes: the URL and the subprotocols offered.
#[repr(C)]
pub(crate) struct Open<'a> {
	pub(crate) url: Slice<'a>,
	pub(crate) protocols: *const Slice<'a>,
	pub(crate) protocol_count: usize,
}

/// The bit of [`websocket_close_info`]'s result saying the close was clean.
pub(crate) const CLEAN: u32 = 1 << 16;

// host.ts reads these at the offsets a 32-bit module lays them out at.
#[cfg(target_pointer_width = "32")]
const _: () = {
	use std::mem::offset_of;
	assert!(offset_of!(Open<'_>, protocols) == 8);
	assert!(offset_of!(Open<'_>, protocol_count) == 12);
};

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rust2-web/websocket@1")]
unsafe extern "C" {
	/// `new WebSocket(url, protocols)`, receiving `arraybuffer`s: 0 with the socket's record
	/// at `out`, which its token's drop or the module's unload closes; 1 with what it threw
	/// there; or 2 where the runtime has no `WebSocket`.
	pub(crate) fn websocket_new(open: &Open<'_>, out: &mut Option<JsHandle>) -> u32;
	/// A promise that resolves once the socket opens, or rejects with the `close` event of a
	/// close before.
	pub(crate) fn websocket_opened(socket: JsRef<'_>) -> Js<Promise>;
	/// The socket's messages: a `Uint8Array` of each binary one, and a text one's own
	/// value, which [`websocket_text`] reads. It closes once the socket closes cleanly, and
	/// errors with the `close` event otherwise.
	pub(crate) fn websocket_messages(socket: JsRef<'_>) -> Js<ReadableStream>;
	/// `socket.protocol` as UTF-8, or none where it is empty.
	pub(crate) fn websocket_protocol(socket: JsRef<'_>) -> Option<JsHandle>;
	/// A text message's UTF-8, or none for a value of another kind.
	pub(crate) fn websocket_text(message: JsRef<'_>) -> Option<JsHandle>;
	/// `socket.send()` of the `len` bytes at `data`, as a text message's UTF-8 with `text` 1:
	/// 0, or 1 where the socket is not open, as once it is closing, when `send()` would
	/// drop it.
	pub(crate) fn websocket_send(socket: JsRef<'_>, data: *const u8, len: usize, text: u32) -> u32;
	/// None while `socket.bufferedAmount` is no more than `threshold`, else a promise that
	/// resolves once it is, or rejects once the socket is closing.
	pub(crate) fn websocket_drained(socket: JsRef<'_>, threshold: f64) -> Option<Js<Promise>>;
	/// `socket.close(code, reason)`, the reason the `len` bytes of UTF-8 at `reason`: 0, or 1
	/// with what it threw at `out`.
	pub(crate) fn websocket_close(
		socket: JsRef<'_>,
		code: u32,
		reason: *const u8,
		len: usize,
		out: &mut Option<JsHandle>,
	) -> u32;
	/// A promise of the socket's `close` event.
	pub(crate) fn websocket_closed(socket: JsRef<'_>) -> Js<Promise>;
	/// A `close` event's code, with [`CLEAN`] where it was clean, and its reason as UTF-8 at
	/// `reason`.
	pub(crate) fn websocket_close_info(event: JsRef<'_>, reason: &mut Option<JsHandle>) -> u32;
}

/// Off the web no runtime hands out a token, so no socket exists to call these with: they
/// only let a crate holding sockets build and link for every target.
#[cfg(not(target_family = "wasm"))]
mod native {
	use super::*;

	fn none() -> ! {
		unreachable!("a WebSocket exists only in a web module")
	}

	pub(crate) unsafe fn websocket_new(_: &Open<'_>, _: &mut Option<JsHandle>) -> u32 {
		// No runtime: the same answer a runtime without `WebSocket` gives.
		2
	}
	pub(crate) unsafe fn websocket_opened(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn websocket_messages(_: JsRef<'_>) -> Js<ReadableStream> {
		none()
	}
	pub(crate) unsafe fn websocket_protocol(_: JsRef<'_>) -> Option<JsHandle> {
		none()
	}
	pub(crate) unsafe fn websocket_text(_: JsRef<'_>) -> Option<JsHandle> {
		none()
	}
	pub(crate) unsafe fn websocket_send(_: JsRef<'_>, _: *const u8, _: usize, _: u32) -> u32 {
		none()
	}
	pub(crate) unsafe fn websocket_drained(_: JsRef<'_>, _: f64) -> Option<Js<Promise>> {
		none()
	}
	pub(crate) unsafe fn websocket_close(
		_: JsRef<'_>,
		_: u32,
		_: *const u8,
		_: usize,
		_: &mut Option<JsHandle>,
	) -> u32 {
		none()
	}
	pub(crate) unsafe fn websocket_closed(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn websocket_close_info(_: JsRef<'_>, _: &mut Option<JsHandle>) -> u32 {
		none()
	}
}

#[cfg(not(target_family = "wasm"))]
pub(crate) use native::*;
