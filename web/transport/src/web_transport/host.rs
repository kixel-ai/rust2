//! What the binding's runtime implements of `WebTransport`, as the host module
//! `rust2-web/webtransport@1` of [`host.ts`](../../../../ffi/wasm/runtime/host.ts), versioned
//! apart so a crate built against another version's ABI is refused at export rather than
//! misread.
//!
//! A session's transport is a token whose drop, or the module's unload, closes it. What
//! JavaScript throws where it refuses a call crosses back as a status or a rejected promise,
//! so Rust gets it as an error rather than the module aborting.

use rust2_web_host::{Js, JsHandle, JsRef, Promise, ReadableStream, WritableStream};

use crate::js::Slice;

/// What [`webtransport_new`] takes: the URL, and each of [`super::Options`].
#[repr(C)]
pub(crate) struct Connect<'a> {
	pub(crate) url: Slice<'a>,
	pub(crate) hashes: *const [u8; 32],
	pub(crate) hash_count: usize,
	pub(crate) protocols: *const Slice<'a>,
	pub(crate) protocol_count: usize,
	/// [`POOLING`] and [`UNRELIABLE`].
	pub(crate) flags: u32,
	/// 0 for `default`, 1 for `throughput`, or 2 for `low-latency`.
	pub(crate) congestion: u32,
}

/// [`Connect::flags`]' bit allowing pooling.
pub(crate) const POOLING: u32 = 1;
/// [`Connect::flags`]' bit requiring unreliable transport.
pub(crate) const UNRELIABLE: u32 = 2;

/// A bidirectional stream's halves, as [`webtransport_bidi`] writes them.
#[repr(C)]
pub(crate) struct Bidi {
	pub(crate) readable: Option<Js<ReadableStream>>,
	pub(crate) writable: Option<Js<WritableStream>>,
}

/// A session's datagrams, as [`webtransport_datagrams`] writes them: their readable, and the
/// writer [`webtransport_send_datagram`] writes through.
#[repr(C)]
pub(crate) struct Datagrams {
	pub(crate) readable: Option<Js<ReadableStream>>,
	pub(crate) writer: Option<JsHandle>,
}

/// How many fields of a `WebTransportConnectionStats` [`webtransport_stats_read`] reads.
pub(crate) const STATS: usize = 10;

/// What [`webtransport_stats_read`] writes: a bit for each field the browser reported, in
/// [`super::stats`]'s order, and each one's value.
#[repr(C)]
pub(crate) struct StatsOut {
	pub(crate) present: u32,
	pub(crate) values: [f64; STATS],
}

// host.ts reads and writes these at the offsets a 32-bit module lays them out at.
#[cfg(target_pointer_width = "32")]
const _: () = {
	use std::mem::{offset_of, size_of};
	assert!(offset_of!(Connect<'_>, hashes) == 8);
	assert!(offset_of!(Connect<'_>, hash_count) == 12);
	assert!(offset_of!(Connect<'_>, protocols) == 16);
	assert!(offset_of!(Connect<'_>, protocol_count) == 20);
	assert!(offset_of!(Connect<'_>, flags) == 24);
	assert!(offset_of!(Connect<'_>, congestion) == 28);
	assert!(offset_of!(Bidi, writable) == 4);
	assert!(offset_of!(Datagrams, writer) == 4);
	assert!(offset_of!(StatsOut, values) == 8 && size_of::<StatsOut>() == 8 + 8 * STATS);
};

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rust2-web/webtransport@1")]
unsafe extern "C" {
	/// `new WebTransport(url, options)`: 0 with the transport at `out`, which its token's
	/// drop or the module's unload closes; 1 with what it threw there; or 2 where the runtime
	/// has no `WebTransport`.
	pub(crate) fn webtransport_new(options: &Connect<'_>, out: &mut Option<JsHandle>) -> u32;
	/// `transport.ready`.
	pub(crate) fn webtransport_ready(transport: JsRef<'_>) -> Js<Promise>;
	/// `transport.closed`.
	pub(crate) fn webtransport_closed(transport: JsRef<'_>) -> Js<Promise>;
	/// A `WebTransportCloseInfo`'s `closeCode`, with its `reason` as UTF-8 at `reason`.
	pub(crate) fn webtransport_close_info(info: JsRef<'_>, reason: &mut Option<JsHandle>) -> u32;
	/// `transport.protocol` as UTF-8, or none where it is empty or the browser has none.
	pub(crate) fn webtransport_protocol(transport: JsRef<'_>) -> Option<JsHandle>;
	/// `transport.incomingBidirectionalStreams` with `bi` 1, else
	/// `incomingUnidirectionalStreams`.
	pub(crate) fn webtransport_incoming(transport: JsRef<'_>, bi: u32) -> Js<ReadableStream>;
	/// `transport.datagrams`' readable, and a writer of its writable: `createWritable()`'s
	/// where the browser has it, else `writable`'s.
	pub(crate) fn webtransport_datagrams(transport: JsRef<'_>, out: &mut Datagrams);
	/// Write the `len` bytes at `data` as a datagram unless the datagrams written and not yet
	/// taken by the browser would then pass `budget` bytes: 0 once queued, 1 where they
	/// would, or 2 where the writable failed, with what it failed with at `out` once
	/// JavaScript has seen it.
	pub(crate) fn webtransport_send_datagram(
		writer: JsRef<'_>,
		data: *const u8,
		len: usize,
		budget: usize,
		out: &mut Option<JsHandle>,
	) -> u32;
	/// `transport.datagrams.maxDatagramSize`.
	pub(crate) fn webtransport_max_datagram_size(transport: JsRef<'_>) -> u32;
	/// `transport.createBidirectionalStream()` with `bi` 1, else
	/// `createUnidirectionalStream()`, each asked to wait for the peer's stream credit: a
	/// promise rejected with what it threw where it throws.
	pub(crate) fn webtransport_open(transport: JsRef<'_>, bi: u32) -> Js<Promise>;
	/// A `WebTransportBidirectionalStream`'s halves.
	pub(crate) fn webtransport_bidi(stream: JsRef<'_>, out: &mut Bidi);
	/// `transport.close({ closeCode, reason })`, the reason the `len` bytes of UTF-8 at `reason`.
	pub(crate) fn webtransport_close(transport: JsRef<'_>, code: u32, reason: *const u8, len: usize);
	/// `transport.getStats()`, a promise rejected with what it threw where it throws, or none
	/// where the browser has no `getStats`.
	pub(crate) fn webtransport_stats(transport: JsRef<'_>) -> Option<Js<Promise>>;
	/// What a `WebTransportConnectionStats` reports, at `out`.
	pub(crate) fn webtransport_stats_read(stats: JsRef<'_>, out: &mut StatsOut);
	/// A `WebTransportError` of a stream with `code`, which a reset or stop sends.
	pub(crate) fn webtransport_stream_error(code: u32) -> JsHandle;
	/// Set a send stream's `sendOrder` to `order`: 1, or 0 where the browser has none.
	pub(crate) fn webtransport_send_order(stream: JsRef<'_>, order: f64) -> u32;
	/// 1 where `value` is the `NetworkError` `DOMException` Chromium fails a stream with
	/// where the peer's stop or reset reaches it mid-write, which carries no code, else 0.
	pub(crate) fn webtransport_aborted(value: JsRef<'_>) -> u32;
}

/// Off the web no runtime hands out a token, so no session exists to call these with: they
/// only let a crate holding sessions build and link for every target.
#[cfg(not(target_family = "wasm"))]
mod native {
	use super::*;

	fn none() -> ! {
		unreachable!("a WebTransport session exists only in a web module")
	}

	pub(crate) unsafe fn webtransport_new(_: &Connect<'_>, _: &mut Option<JsHandle>) -> u32 {
		// No runtime: the same answer a runtime without `WebTransport` gives.
		2
	}
	pub(crate) unsafe fn webtransport_ready(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn webtransport_closed(_: JsRef<'_>) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn webtransport_close_info(_: JsRef<'_>, _: &mut Option<JsHandle>) -> u32 {
		none()
	}
	pub(crate) unsafe fn webtransport_protocol(_: JsRef<'_>) -> Option<JsHandle> {
		none()
	}
	pub(crate) unsafe fn webtransport_incoming(_: JsRef<'_>, _: u32) -> Js<ReadableStream> {
		none()
	}
	pub(crate) unsafe fn webtransport_datagrams(_: JsRef<'_>, _: &mut Datagrams) {
		none()
	}
	pub(crate) unsafe fn webtransport_send_datagram(
		_: JsRef<'_>,
		_: *const u8,
		_: usize,
		_: usize,
		_: &mut Option<JsHandle>,
	) -> u32 {
		none()
	}
	pub(crate) unsafe fn webtransport_max_datagram_size(_: JsRef<'_>) -> u32 {
		none()
	}
	pub(crate) unsafe fn webtransport_open(_: JsRef<'_>, _: u32) -> Js<Promise> {
		none()
	}
	pub(crate) unsafe fn webtransport_bidi(_: JsRef<'_>, _: &mut Bidi) {
		none()
	}
	pub(crate) unsafe fn webtransport_close(_: JsRef<'_>, _: u32, _: *const u8, _: usize) {
		none()
	}
	pub(crate) unsafe fn webtransport_stats(_: JsRef<'_>) -> Option<Js<Promise>> {
		none()
	}
	pub(crate) unsafe fn webtransport_stats_read(_: JsRef<'_>, _: &mut StatsOut) {
		none()
	}
	pub(crate) unsafe fn webtransport_stream_error(_: u32) -> JsHandle {
		none()
	}
	pub(crate) unsafe fn webtransport_send_order(_: JsRef<'_>, _: f64) -> u32 {
		none()
	}
	pub(crate) unsafe fn webtransport_aborted(_: JsRef<'_>) -> u32 {
		none()
	}
}

#[cfg(not(target_family = "wasm"))]
pub(crate) use native::*;
