use std::future::poll_fn;
use std::marker::PhantomData;
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use rust2_web_host::{Class, Js, JsHandle, JsPromise, JsRef, ReadableStream};

use crate::{Error, host, uint8};

/// What a [`Reader`] yields each chunk of a stream as.
pub trait Chunk: Sized {
	/// The JavaScript type it takes, as [`Error::Chunk`] names it.
	const TYPE: &'static str;

	/// The chunk as this, or itself back if it is of another type.
	fn from_chunk(chunk: JsHandle) -> Result<Self, JsHandle>;
}

/// Any value, as it is.
impl Chunk for JsHandle {
	const TYPE: &'static str = "value";

	fn from_chunk(chunk: JsHandle) -> Result<Self, JsHandle> {
		Ok(chunk)
	}
}

/// An object of the class `C`, such as a `WebTransportBidirectionalStream`.
impl<C: Class> Chunk for Js<C> {
	const TYPE: &'static str = C::NAME;

	fn from_chunk(chunk: JsHandle) -> Result<Self, JsHandle> {
		chunk.cast()
	}
}

/// A `Uint8Array`'s bytes, copied once, keeping each chunk whole, as a datagram is.
impl Chunk for Bytes {
	const TYPE: &'static str = "Uint8Array";

	fn from_chunk(chunk: JsHandle) -> Result<Self, JsHandle> {
		match uint8::len(chunk.as_ref()) {
			Some(len) => Ok(uint8::copied(chunk.as_ref(), 0, len).into()),
			None => Err(chunk),
		}
	}
}

/// A reader's lock on its stream, the read in flight, and the wait for it to close, which
/// [`Reader`] and [`ByteReader`] share.
#[derive(Debug)]
struct Lock {
	reader: JsHandle,
	/// The read in flight, kept across a poll that is abandoned, so the chunk it resolves to
	/// is the next poll's rather than lost.
	read: Option<JsPromise>,
	closed: Option<JsPromise>,
	/// The stream ended: a read now yields nothing, without asking JavaScript.
	done: bool,
	/// [`Self::cancel`] released the lock, which dropping it no longer does.
	released: bool,
}

impl Lock {
	fn new(stream: &Js<ReadableStream>) -> Result<Self, Error> {
		let mut out = None;
		// SAFETY: the stream's handle keeps its token live across the call, and `out` outlives it.
		let status = unsafe { host::stream_reader(stream.as_ref(), &mut out) };
		let Some(value) = out else {
			unreachable!("getReader() hands Rust what it returned or threw")
		};
		match status {
			0 => Ok(Self {
				reader: value,
				read: None,
				closed: None,
				done: false,
				released: false,
			}),
			_ => Err(Error::from_reason(value)),
		}
	}

	/// The next chunk, or `None` once the stream is done.
	fn poll_chunk(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<JsHandle>, Error>> {
		if self.done {
			return Poll::Ready(Ok(None));
		}
		let reader = &self.reader;
		let read = self.read.get_or_insert_with(|| {
			// SAFETY: the reader's handle keeps its token live across the call.
			JsPromise::new(unsafe { host::reader_read(reader.as_ref()) })
		});
		let settled = ready!(read.poll_settled(cx));
		self.read = None;
		let result = settled.map_err(Error::from_reason)?;
		let mut chunk = None;
		// SAFETY: the result's handle keeps its token live across the call, and `chunk`
		// outlives it.
		let done = unsafe { host::read_result(result.as_ref(), &mut chunk) };
		if done != 0 {
			self.done = true;
		}
		Poll::Ready(Ok(chunk))
	}

	fn poll_closed(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		let reader = &self.reader;
		let closed = (self.closed).get_or_insert_with(|| {
			// SAFETY: the reader's handle keeps its token live across the call.
			JsPromise::new(unsafe { host::reader_closed(reader.as_ref()) })
		});
		let settled = ready!(closed.poll_settled(cx));
		self.closed = None;
		Poll::Ready(settled.map(drop).map_err(Error::from_reason))
	}

	fn cancel(&mut self, reason: Option<JsRef<'_>>) {
		if !self.released {
			self.released = true;
			// SAFETY: the reader's handle keeps its token live across the call, as the
			// reason's borrow keeps its.
			unsafe { host::reader_cancel(self.reader.as_ref(), reason) }
		}
	}
}

impl Drop for Lock {
	fn drop(&mut self) {
		self.cancel(None);
	}
}

/// A `ReadableStream`'s default reader, yielding each chunk whole as `T`.
///
/// A read in flight outlives a poll that is abandoned, as by a `select!` or a timeout, so the
/// chunk it resolves to is the next poll's. Dropping the reader cancels the stream and
/// releases its lock.
#[derive(Debug)]
pub struct Reader<T: Chunk = JsHandle> {
	lock: Lock,
	chunk: PhantomData<fn() -> T>,
}

impl<T: Chunk> Reader<T> {
	/// Lock `stream` to a new reader, as `stream.getReader()` does, or the `TypeError` it
	/// throws where the stream is locked already.
	pub fn new(stream: &Js<ReadableStream>) -> Result<Self, Error> {
		Ok(Self {
			lock: Lock::new(stream)?,
			chunk: PhantomData,
		})
	}

	/// The next chunk, or `None` once the stream is done.
	pub fn poll_next(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<T>, Error>> {
		let chunk = ready!(self.lock.poll_chunk(cx))?;
		Poll::Ready(match chunk.map(T::from_chunk).transpose() {
			Ok(chunk) => Ok(chunk),
			Err(chunk) => Err(Error::Chunk {
				expected: T::TYPE,
				chunk,
			}),
		})
	}

	/// The next chunk, or `None` once the stream is done.
	pub async fn next(&mut self) -> Result<Option<T>, Error> {
		poll_fn(|cx| self.poll_next(cx)).await
	}

	/// Once the stream closes, as `reader.closed` resolves, or the error it fails with.
	pub fn poll_closed(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		self.lock.poll_closed(cx)
	}

	/// Once the stream closes, or the error it fails with.
	pub async fn closed(&mut self) -> Result<(), Error> {
		poll_fn(|cx| self.lock.poll_closed(cx)).await
	}

	/// Cancel the stream with `reason`, which its source's `cancel` receives, and release its
	/// lock, as dropping it does with no reason.
	pub fn cancel(mut self, reason: Option<JsRef<'_>>) {
		self.lock.cancel(reason);
	}
}

/// What a [`ByteReader`] read and has yet to hand out: a `Uint8Array` and where in it the
/// next byte is.
#[derive(Debug)]
struct Unread {
	chunk: JsHandle,
	offset: usize,
	len: usize,
}

/// A `ReadableStream` of `Uint8Array` chunks, read as bytes through its default reader, as
/// any stream of them takes, a byte stream included.
///
/// Each byte is copied once, from the chunk straight into the caller's buffer, and what a
/// chunk holds past that buffer stays in JavaScript for the next read. A read in flight
/// outlives a poll that is abandoned, so the bytes it resolves to are the next poll's.
/// Dropping the reader cancels the stream and releases its lock.
#[derive(Debug)]
pub struct ByteReader {
	lock: Lock,
	unread: Option<Unread>,
}

impl ByteReader {
	/// Lock `stream` to a new default reader, as `stream.getReader()` does, or the
	/// `TypeError` it throws where the stream is locked already.
	pub fn new(stream: &Js<ReadableStream>) -> Result<Self, Error> {
		Ok(Self {
			lock: Lock::new(stream)?,
			unread: None,
		})
	}

	/// Read into `dst`: how many bytes, at least one unless `dst` is empty, or `None` once
	/// the stream is done.
	pub fn poll_read(&mut self, cx: &mut Context<'_>, dst: &mut [u8]) -> Poll<Result<Option<usize>, Error>> {
		if dst.is_empty() {
			return Poll::Ready(Ok(Some(0)));
		}
		loop {
			if let Some(unread) = self.take(dst.len()) {
				let (chunk, offset, len) = unread;
				let (dst, _) = dst.split_at_mut(len);
				uint8::copy(chunk.as_ref(), offset, dst);
				self.advance(len);
				return Poll::Ready(Ok(Some(len)));
			}
			if !ready!(self.poll_fill(cx))? {
				return Poll::Ready(Ok(None));
			}
		}
	}

	/// The next bytes, at least one and at most `max` unless `max` is 0, or `None` once the
	/// stream is done.
	pub fn poll_read_chunk(&mut self, cx: &mut Context<'_>, max: usize) -> Poll<Result<Option<Bytes>, Error>> {
		if max == 0 {
			return Poll::Ready(Ok(Some(Bytes::new())));
		}
		loop {
			if let Some((chunk, offset, len)) = self.take(max) {
				let bytes = uint8::copied(chunk.as_ref(), offset, len);
				self.advance(len);
				return Poll::Ready(Ok(Some(bytes.into())));
			}
			if !ready!(self.poll_fill(cx))? {
				return Poll::Ready(Ok(None));
			}
		}
	}

	/// Read into `dst`: how many bytes, at least one unless `dst` is empty, or `None` once
	/// the stream is done.
	pub async fn read(&mut self, dst: &mut [u8]) -> Result<Option<usize>, Error> {
		poll_fn(|cx| self.poll_read(cx, dst)).await
	}

	/// The next bytes, at least one and at most `max` unless `max` is 0, or `None` once the
	/// stream is done.
	pub async fn read_chunk(&mut self, max: usize) -> Result<Option<Bytes>, Error> {
		poll_fn(|cx| self.poll_read_chunk(cx, max)).await
	}

	/// Once the stream closes, as `reader.closed` resolves, or the error it fails with. It
	/// may close while bytes it read are still unread here.
	pub fn poll_closed(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		self.lock.poll_closed(cx)
	}

	/// Once the stream closes, or the error it fails with.
	pub async fn closed(&mut self) -> Result<(), Error> {
		poll_fn(|cx| self.lock.poll_closed(cx)).await
	}

	/// Cancel the stream with `reason`, which its source's `cancel` receives, and release its
	/// lock, as dropping it does with no reason.
	pub fn cancel(mut self, reason: Option<JsRef<'_>>) {
		self.lock.cancel(reason);
	}

	/// The unread chunk, where the next bytes start in it, and how many of at most `max`
	/// it holds, if it holds any.
	fn take(&self, max: usize) -> Option<(&JsHandle, usize, usize)> {
		let unread = self.unread.as_ref()?;
		let left = unread.len.checked_sub(unread.offset)?;
		(left > 0).then_some((&unread.chunk, unread.offset, left.min(max)))
	}

	/// Hand out `n` bytes of the unread chunk, which [`Self::take`] found it holds.
	fn advance(&mut self, n: usize) {
		if let Some(unread) = &mut self.unread {
			unread.offset = unread.offset.saturating_add(n);
			if unread.offset >= unread.len {
				self.unread = None;
			}
		}
	}

	/// Read the next chunk into [`Self::unread`]: whether it read one, which it does not once
	/// the stream is done.
	fn poll_fill(&mut self, cx: &mut Context<'_>) -> Poll<Result<bool, Error>> {
		let chunk = ready!(self.lock.poll_chunk(cx))?;
		let Some(chunk) = chunk else {
			return Poll::Ready(Ok(false));
		};
		let Some(len) = uint8::len(chunk.as_ref()) else {
			return Poll::Ready(Err(Error::Chunk {
				expected: <Bytes as Chunk>::TYPE,
				chunk,
			}));
		};
		// An empty chunk leaves nothing unread, so the caller reads again.
		self.unread = Some(Unread { chunk, offset: 0, len });
		Poll::Ready(Ok(true))
	}
}
