use std::future::poll_fn;
use std::task::{Context, Poll};

use bytes::Bytes;
use rust2_web_host::{Js, JsHandle, ReadableStream, WritableStream};
use rust2_web_streams::{ByteReader, Writer};

use super::{Error, host};
use crate::js;

/// The highest `sendOrder` a `long long` holds as a JavaScript number: 2^63 less 1024.
pub(super) const MAX_ORDER: f64 = 9_223_372_036_854_774_784.0;

/// What a stream failed with: [`Error::Stream`] with no code for the `NetworkError`
/// Chromium fails one with where the peer's stop or reset reaches it mid-write, rather than
/// the `WebTransportError` carrying the code it gives otherwise.
fn failed(error: rust2_web_streams::Error) -> Error {
	if let rust2_web_streams::Error::Other(reason) = &error {
		// SAFETY: the reason's handle keeps its token live across the call.
		if unsafe { host::webtransport_aborted(reason.value().as_ref()) } == 1 {
			return Error::Stream {
				code: None,
				reason: reason.clone(),
			};
		}
	}
	error.into()
}

/// A `WebTransportError` of a stream with `code`, which a reset or stop sends the peer.
fn stream_error(code: u8) -> JsHandle {
	// SAFETY: the call takes a plain integer and returns a new token.
	unsafe { host::webtransport_stream_error(code.into()) }
}

/// A stream this side writes: a `WebTransportSendStream`, or the writable half of a
/// bidirectional one.
///
/// A write waits while the browser pushes back, leaving the caller's buffer untouched until
/// a poll accepts it whole. Dropping it before [`Self::finish`] resets it with code 0, so the
/// peer never takes a truncated stream for a whole one; a finished one still sends what it
/// queued.
#[derive(Debug)]
pub struct SendStream {
	stream: Js<WritableStream>,
	/// The stream's writer, until a reset aborts it.
	writer: Option<Writer>,
	finished: bool,
}

impl SendStream {
	pub(crate) fn new(stream: Js<WritableStream>) -> Result<Self, Error> {
		let writer = Writer::new(&stream)?;
		Ok(Self {
			stream,
			writer: Some(writer),
			finished: false,
		})
	}

	/// Write `buf` whole once the browser takes more: its length.
	pub fn poll_write(&mut self, cx: &mut Context<'_>, buf: &[u8]) -> Poll<Result<usize, Error>> {
		let Some(writer) = &mut self.writer else {
			return Poll::Ready(Err(Error::Done));
		};
		writer.poll_write(cx, buf).map_err(failed)
	}

	/// Write `buf` whole once the browser takes more.
	pub async fn write(&mut self, buf: &[u8]) -> Result<(), Error> {
		poll_fn(|cx| self.poll_write(cx, buf)).await.map(drop)
	}

	/// Finish the stream once the browser sends what it queued, as `close()` does: the peer
	/// reads to its end. A write after fails with [`Error::Done`], and [`Self::poll_closed`]
	/// says once it is through.
	pub fn finish(&mut self) -> Result<(), Error> {
		let Some(writer) = &mut self.writer else {
			return Err(Error::Done);
		};
		self.finished = true;
		match writer.poll_close(&mut js::noop()) {
			Poll::Ready(Err(error)) => Err(failed(error)),
			Poll::Ready(Ok(())) | Poll::Pending => Ok(()),
		}
	}

	/// Reset the stream with `code`, as `abort()` with a `WebTransportError` does: the browser
	/// drops what it queued and the peer's read fails with the code. A write after fails with
	/// [`Error::Done`]; it does nothing once the stream is reset already.
	pub fn reset(&mut self, code: u8) {
		if let Some(writer) = self.writer.take() {
			writer.abort(Some(stream_error(code).as_ref()));
		}
	}

	/// Set the stream's priority, as its `sendOrder`: the browser sends what a stream of a
	/// higher one queued first, though it may arrive later. One further than 2^53 from 0 is
	/// the nearest a JavaScript number holds, keeping the order but perhaps tying another.
	/// Fails with [`Error::Unsupported`] where the browser has no `sendOrder`, as Chromium
	/// has none.
	pub fn set_priority(&mut self, priority: i64) -> Result<(), Error> {
		// Rounded to the nearest, as JavaScript's `Number` of a `bigint` rounds it, short of
		// 2^63, which `long long` would wrap to the lowest order.
		let order = (priority as f64).min(MAX_ORDER);
		// SAFETY: the stream's handle keeps its token live across the call.
		match unsafe { host::webtransport_send_order(self.stream.as_ref(), order) } {
			0 => Err(Error::Unsupported("sendOrder")),
			_ => Ok(()),
		}
	}

	/// Once the stream is closed: finished and sent, or failed, as when the peer stops it
	/// ([`Error::Stream`] with its code) or the session ends. Fails with [`Error::Done`] once
	/// this side reset it.
	pub fn poll_closed(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		let Some(writer) = &mut self.writer else {
			return Poll::Ready(Err(Error::Done));
		};
		writer.poll_closed(cx).map_err(failed)
	}

	/// Once the stream is closed, or why it failed.
	pub async fn closed(&mut self) -> Result<(), Error> {
		poll_fn(|cx| self.poll_closed(cx)).await
	}
}

impl Drop for SendStream {
	fn drop(&mut self) {
		if !self.finished {
			self.reset(0);
		}
	}
}

/// A stream this side reads: a `WebTransportReceiveStream`, or the readable half of a
/// bidirectional one.
///
/// A read in flight outlives a poll that is abandoned, so the bytes it resolves to are the
/// next poll's. Dropping it before it is read to its end stops it with code 0, so the peer
/// sends no more.
#[derive(Debug)]
pub struct RecvStream {
	/// The stream's reader, until a stop cancels it.
	reader: Option<ByteReader>,
}

impl RecvStream {
	pub(crate) fn new(stream: &Js<ReadableStream>) -> Result<Self, Error> {
		Ok(Self {
			reader: Some(ByteReader::new(stream)?),
		})
	}

	/// Read into `dst`: how many bytes, at least one unless `dst` is empty, or `None` once
	/// the peer finished the stream and every byte was read.
	pub fn poll_read(&mut self, cx: &mut Context<'_>, dst: &mut [u8]) -> Poll<Result<Option<usize>, Error>> {
		let Some(reader) = &mut self.reader else {
			return Poll::Ready(Err(Error::Done));
		};
		reader.poll_read(cx, dst).map_err(failed)
	}

	/// The next bytes, at least one and at most `max` unless `max` is 0, or `None` once the
	/// peer finished the stream and every byte was read.
	pub fn poll_read_chunk(&mut self, cx: &mut Context<'_>, max: usize) -> Poll<Result<Option<Bytes>, Error>> {
		let Some(reader) = &mut self.reader else {
			return Poll::Ready(Err(Error::Done));
		};
		reader.poll_read_chunk(cx, max).map_err(failed)
	}

	/// Read into `dst`: how many bytes, or `None` once every byte was read.
	pub async fn read(&mut self, dst: &mut [u8]) -> Result<Option<usize>, Error> {
		poll_fn(|cx| self.poll_read(cx, dst)).await
	}

	/// The next bytes, at most `max`, or `None` once every byte was read.
	pub async fn read_chunk(&mut self, max: usize) -> Result<Option<Bytes>, Error> {
		poll_fn(|cx| self.poll_read_chunk(cx, max)).await
	}

	/// Stop the stream with `code`, as `cancel()` with a `WebTransportError` does: the browser
	/// drops what arrived unread and asks the peer to send no more. A read after fails with
	/// [`Error::Done`]; it does nothing once the stream is stopped already.
	pub fn stop(&mut self, code: u8) {
		if let Some(reader) = self.reader.take() {
			reader.cancel(Some(stream_error(code).as_ref()));
		}
	}

	/// Once the peer finished the stream and the browser handed over every byte, which may
	/// still be unread here, or why it failed, as when the peer resets it ([`Error::Stream`]
	/// with its code) or the session ends. Fails with [`Error::Done`] once this side stopped it.
	pub fn poll_closed(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		let Some(reader) = &mut self.reader else {
			return Poll::Ready(Err(Error::Done));
		};
		reader.poll_closed(cx).map_err(failed)
	}

	/// Once the peer finished the stream, or why it failed.
	pub async fn closed(&mut self) -> Result<(), Error> {
		poll_fn(|cx| self.poll_closed(cx)).await
	}
}
