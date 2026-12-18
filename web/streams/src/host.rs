//! What the binding's runtime implements of the Streams API, as the host module
//! `rust2-web/streams@1` of [`host.ts`](../../../ffi/wasm/runtime/host.ts), versioned apart so
//! a crate built against another version's ABI is refused at export rather than misread.
//!
//! A reader or writer is a token of the JavaScript object, and each promise it awaits a
//! `Js<Promise>` that [`rust2_web_host::JsPromise`] watches. What JavaScript throws where a
//! stream refuses a call crosses back as a status, so Rust gets it as an error rather than
//! the module aborting.

use rust2_web_host::{Js, JsHandle, JsRef, Promise};

/// What [`error_info`] writes of a reason: its message, as UTF-8 in a `Uint8Array`, and a
/// `WebTransportError`'s `streamErrorCode`, where it has one.
#[repr(C)]
pub(crate) struct Info {
	pub(crate) message: Option<JsHandle>,
	pub(crate) has_code: u32,
	pub(crate) code: u32,
}

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rust2-web/streams@1")]
unsafe extern "C" {
	/// `stream.getReader()`: 0 with the reader at `out`, or 1 with what it threw there.
	pub(crate) fn stream_reader(stream: JsRef<'_>, out: &mut Option<JsHandle>) -> u32;
	/// `reader.read()`.
	pub(crate) fn reader_read(reader: JsRef<'_>) -> Js<Promise>;
	/// What a read resolved to: 1 once the stream is done, else 0 with its chunk at `out`.
	pub(crate) fn read_result(result: JsRef<'_>, out: &mut Option<JsHandle>) -> u32;
	/// `reader.closed`.
	pub(crate) fn reader_closed(reader: JsRef<'_>) -> Js<Promise>;
	/// `reader.cancel(reason)`, whose outcome nothing awaits, then `reader.releaseLock()`.
	pub(crate) fn reader_cancel(reader: JsRef<'_>, reason: Option<JsRef<'_>>);
	/// Whether the value is a `Uint8Array`, 1 with its length at `out`, or 0.
	pub(crate) fn bytes_len(value: JsRef<'_>, out: &mut u32) -> u32;
	/// Copy the `len` bytes of the `Uint8Array` from `offset` to `dst`.
	pub(crate) fn bytes_copy(value: JsRef<'_>, offset: usize, dst: *mut u8, len: usize);
	/// `stream.getWriter()`: 0 with the writer at `out`, or 1 with what it threw there.
	pub(crate) fn stream_writer(stream: JsRef<'_>, out: &mut Option<JsHandle>) -> u32;
	/// None while `writer.desiredSize` is above 0, else `writer.ready`.
	pub(crate) fn writer_ready(writer: JsRef<'_>) -> Option<Js<Promise>>;
	/// `writer.write()` of a `Uint8Array` copy of the `len` bytes at `data`, whose failure
	/// errors the stream, which the next `ready` or `close()` rejects with.
	pub(crate) fn writer_write(writer: JsRef<'_>, data: *const u8, len: usize);
	/// `writer.write(value)`, as [`writer_write`].
	pub(crate) fn writer_write_value(writer: JsRef<'_>, value: JsRef<'_>);
	/// `writer.close()`.
	pub(crate) fn writer_close(writer: JsRef<'_>) -> Js<Promise>;
	/// `writer.closed`.
	pub(crate) fn writer_closed(writer: JsRef<'_>) -> Js<Promise>;
	/// `writer.abort(reason)`, whose outcome nothing awaits, then `writer.releaseLock()`.
	pub(crate) fn writer_abort(writer: JsRef<'_>, reason: Option<JsRef<'_>>);
	/// With `close` 1, `writer.close()`, whose outcome nothing awaits; then `writer.releaseLock()`.
	pub(crate) fn writer_release(writer: JsRef<'_>, close: u32);
	/// What a stream failed with: 1 a `TypeError`, 2 a `DOMException` named `AbortError`, 3 a
	/// `WebTransportError` of a stream, 4 of a session, else 0, with its [`Info`] at `out`.
	pub(crate) fn error_info(reason: JsRef<'_>, out: &mut Info) -> u32;
}

/// Off the web no runtime hands out a token, so no handle exists to call these with: they
/// only let a crate holding readers and writers build and link for every target.
#[cfg(not(target_family = "wasm"))]
mod native {
	use super::*;

	fn none() -> ! {
		unreachable!("a JavaScript stream exists only in a web module")
	}

	pub(crate) unsafe fn stream_reader(_: JsRef<'_>, _: &mut Option<JsHandle>) -> u32 {
		none()
	}
	pub(crate) unsafe fn reader_read(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn read_result(_: JsRef<'_>, _: &mut Option<JsHandle>) -> u32 {
		none()
	}
	pub(crate) unsafe fn reader_closed(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn reader_cancel(_: JsRef<'_>, _: Option<JsRef<'_>>) {
		none()
	}
	pub(crate) unsafe fn bytes_len(_: JsRef<'_>, _: &mut u32) -> u32 {
		none()
	}
	pub(crate) unsafe fn bytes_copy(_: JsRef<'_>, _: usize, _: *mut u8, _: usize) {
		none()
	}
	pub(crate) unsafe fn stream_writer(_: JsRef<'_>, _: &mut Option<JsHandle>) -> u32 {
		none()
	}
	pub(crate) unsafe fn writer_ready(_: JsRef<'_>) -> Option<Js<Promise>> {
		none()
	}
	pub(crate) unsafe fn writer_write(_: JsRef<'_>, _: *const u8, _: usize) {
		none()
	}
	pub(crate) unsafe fn writer_write_value(_: JsRef<'_>, _: JsRef<'_>) {
		none()
	}
	pub(crate) unsafe fn writer_close(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn writer_closed(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn writer_abort(_: JsRef<'_>, _: Option<JsRef<'_>>) {
		none()
	}
	pub(crate) unsafe fn writer_release(_: JsRef<'_>, _: u32) {
		none()
	}
	pub(crate) unsafe fn error_info(_: JsRef<'_>, _: &mut Info) -> u32 {
		none()
	}
}

#[cfg(not(target_family = "wasm"))]
pub(crate) use native::*;
