use std::future::poll_fn;
use std::task::{Context, Poll, ready};

use rust2_web_host::{Js, JsHandle, JsPromise, JsRef, WritableStream};

use crate::{Error, host};

/// Where a [`Writer`] is in its stream's life.
#[derive(Debug)]
enum State {
	/// Writable, waiting for `ready` where the stream pushes back.
	Open { ready: Option<JsPromise> },
	/// `close()` was called, which this waits for.
	Closing(JsPromise),
	/// The stream closed.
	Closed,
	/// [`Writer::abort`] aborted the stream and released its lock.
	Aborted,
}

/// A `WritableStream`'s default writer, writing bytes as `Uint8Array` chunks or any value.
///
/// A write waits for the stream's `ready` where it pushes back, so the caller's buffer is
/// untouched until a poll accepts it whole; a write the stream fails errors it, and the next
/// write or close returns that error. Dropping the writer closes the stream, flushing what it
/// queued, and releases its lock.
#[derive(Debug)]
pub struct Writer {
	writer: JsHandle,
	state: State,
	closed: Option<JsPromise>,
}

impl Writer {
	/// Lock `stream` to a new writer, as `stream.getWriter()` does, or the `TypeError` it
	/// throws where the stream is locked already.
	pub fn new(stream: &Js<WritableStream>) -> Result<Self, Error> {
		let mut out = None;
		// SAFETY: the stream's handle keeps its token live across the call, and `out` outlives it.
		let status = unsafe { host::stream_writer(stream.as_ref(), &mut out) };
		let Some(value) = out else {
			unreachable!("getWriter() hands Rust what it returned or threw")
		};
		match status {
			0 => Ok(Self {
				writer: value,
				state: State::Open { ready: None },
				closed: None,
			}),
			_ => Err(Error::from_reason(value)),
		}
	}

	/// Once the stream takes another chunk without pushing back, as `writer.ready` resolves,
	/// or the error the stream failed with.
	pub fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		let State::Open { ready } = &mut self.state else {
			return Poll::Ready(Err(Error::Closed));
		};
		let writer = &self.writer;
		let waiting = match ready {
			Some(waiting) => waiting,
			// SAFETY: the writer's handle keeps its token live across the call.
			None => match unsafe { host::writer_ready(writer.as_ref()) } {
				None => return Poll::Ready(Ok(())),
				Some(promise) => ready.insert(JsPromise::new(promise)),
			},
		};
		let settled = ready!(waiting.poll_settled(cx));
		*ready = None;
		Poll::Ready(settled.map(drop).map_err(Error::from_reason))
	}

	/// Write `buf` whole as a `Uint8Array` once the stream is ready: its length.
	pub fn poll_write(&mut self, cx: &mut Context<'_>, buf: &[u8]) -> Poll<Result<usize, Error>> {
		ready!(self.poll_ready(cx))?;
		if !buf.is_empty() {
			// SAFETY: the writer's handle keeps its token live, and `buf` is readable for its
			// length, across the call, which copies it.
			unsafe { host::writer_write(self.writer.as_ref(), buf.as_ptr(), buf.len()) }
		}
		Poll::Ready(Ok(buf.len()))
	}

	/// Write `value` once the stream is ready.
	pub fn poll_write_value(&mut self, cx: &mut Context<'_>, value: JsRef<'_>) -> Poll<Result<(), Error>> {
		ready!(self.poll_ready(cx))?;
		// SAFETY: the writer's handle and the value's borrow keep their tokens live across the call.
		unsafe { host::writer_write_value(self.writer.as_ref(), value) }
		Poll::Ready(Ok(()))
	}

	/// Close the stream once it wrote every chunk, as `writer.close()` does, or the error the
	/// stream failed with. It is done once closed, and a write after fails with
	/// [`Error::Closed`].
	pub fn poll_close(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		if let State::Open { .. } = self.state {
			// SAFETY: the writer's handle keeps its token live across the call.
			let promise = unsafe { host::writer_close(self.writer.as_ref()) };
			self.state = State::Closing(JsPromise::new(promise));
		}
		let State::Closing(closing) = &mut self.state else {
			return Poll::Ready(Ok(()));
		};
		let settled = ready!(closing.poll_settled(cx));
		self.state = State::Closed;
		Poll::Ready(settled.map(drop).map_err(Error::from_reason))
	}

	/// Once the stream closes, as `writer.closed` resolves, or the error it fails with.
	pub fn poll_closed(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		let writer = &self.writer;
		let closed = (self.closed).get_or_insert_with(|| {
			// SAFETY: the writer's handle keeps its token live across the call.
			JsPromise::new(unsafe { host::writer_closed(writer.as_ref()) })
		});
		let settled = ready!(closed.poll_settled(cx));
		self.closed = None;
		Poll::Ready(settled.map(drop).map_err(Error::from_reason))
	}

	/// Once the stream takes another chunk without pushing back, or the error it failed with.
	pub async fn ready(&mut self) -> Result<(), Error> {
		poll_fn(|cx| self.poll_ready(cx)).await
	}

	/// Write `buf` whole as a `Uint8Array` once the stream is ready.
	pub async fn write(&mut self, buf: &[u8]) -> Result<(), Error> {
		poll_fn(|cx| self.poll_write(cx, buf)).await.map(drop)
	}

	/// Write `value` once the stream is ready.
	pub async fn write_value(&mut self, value: JsRef<'_>) -> Result<(), Error> {
		poll_fn(|cx| self.poll_write_value(cx, value)).await
	}

	/// Close the stream once it wrote every chunk, or the error the stream failed with.
	pub async fn close(&mut self) -> Result<(), Error> {
		poll_fn(|cx| self.poll_close(cx)).await
	}

	/// Once the stream closes, or the error it fails with.
	pub async fn closed(&mut self) -> Result<(), Error> {
		poll_fn(|cx| self.poll_closed(cx)).await
	}

	/// Abort the stream with `reason`, which its sink's `abort` receives, dropping what it
	/// queued, and release its lock.
	pub fn abort(mut self, reason: Option<JsRef<'_>>) {
		self.state = State::Aborted;
		// SAFETY: the writer's handle keeps its token live across the call, as the reason's
		// borrow keeps its.
		unsafe { host::writer_abort(self.writer.as_ref(), reason) }
	}
}

impl Drop for Writer {
	fn drop(&mut self) {
		let close = match self.state {
			State::Open { .. } => 1,
			State::Closing(_) | State::Closed => 0,
			State::Aborted => return,
		};
		// SAFETY: the writer's handle keeps its token live across the call.
		unsafe { host::writer_release(self.writer.as_ref(), close) }
	}
}
