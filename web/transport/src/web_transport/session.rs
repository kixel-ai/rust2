use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use kio::{Bridge, Waiter};
use rust2_web_host::{Js, JsHandle, JsPromise, JsRef, ReadableStream, WebTransport, WritableStream};
use rust2_web_streams::Reader;
use url::Url;

use super::host::{self, Bidi, Datagrams};
use super::{CongestionControl, Error, Options, RecvStream, SendStream, Stats, stats};
use crate::js::{self, Slice};

rust2_web_host::class! {
	/// `WebTransportBidirectionalStream`, which a session's incoming bidirectional streams yield.
	WebTransportBidirectionalStream,
}

/// The most bytes of UTF-8 a close's reason reaches the peer with.
const REASON: usize = 1024;

/// The most bytes of datagrams [`Session::send_datagram`] leaves the browser holding unsent:
/// a burst fits whole, as Chromium's and Firefox's writables push back past one datagram,
/// while a sender outpacing the network loses the excess rather than buffering it unbounded.
pub const DATAGRAM_BUFFER: usize = 64 * 1024;

/// A session connecting, as [`Session::connect`] starts it: a future of the session once its
/// handshake completes, or why it failed. Dropping it before then closes the session.
#[derive(Debug)]
pub struct Connecting {
	state: Connect,
}

#[derive(Debug)]
enum Connect {
	/// `new WebTransport()` refused, or the browser has none.
	Failed(Error),
	/// Waiting for `ready`.
	Handshake {
		transport: Js<WebTransport>,
		ready: JsPromise,
	},
	/// Polled to its end.
	Done,
}

impl Connecting {
	/// Poll it, as [`Future::poll`] does without pinning it.
	///
	/// # Panics
	/// Polled again once it finished.
	pub fn poll_connected(&mut self, cx: &mut Context<'_>) -> Poll<Result<Session, Error>> {
		if let Connect::Handshake { ready, .. } = &mut self.state
			&& let Err(reason) = ready!(ready.poll_settled(cx))
		{
			// Its transport's drop releases what the failed handshake left.
			self.state = Connect::Done;
			return Poll::Ready(Err(Error::from_reason(reason)));
		}
		match std::mem::replace(&mut self.state, Connect::Done) {
			Connect::Failed(error) => Poll::Ready(Err(error)),
			Connect::Handshake { transport, .. } => Poll::Ready(Session::new(transport)),
			#[expect(clippy::panic, reason = "a future polled after it finished, which Future allows")]
			Connect::Done => panic!("a Connecting is polled after it finished"),
		}
	}
}

impl Future for Connecting {
	type Output = Result<Session, Error>;

	fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
		self.get_mut().poll_connected(cx)
	}
}

/// How the session ended, once it has: what `closed` waits for, kept for each wait after.
#[derive(Debug)]
enum Closed {
	Watching(JsPromise),
	Ended(Error),
}

impl Closed {
	fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Error> {
		let error = match self {
			Self::Ended(error) => return Poll::Ready(error.clone()),
			Self::Watching(closed) => match ready!(closed.poll_settled(cx)) {
				Ok(info) => close_info(&info),
				Err(reason) => Error::from_reason(reason),
			},
		};
		*self = Self::Ended(error.clone());
		Poll::Ready(error)
	}
}

/// The close a `WebTransportCloseInfo` says.
fn close_info(info: &JsHandle) -> Error {
	let mut reason = None;
	// SAFETY: the info's handle keeps its token live across the call, and `reason` outlives it.
	let code = unsafe { host::webtransport_close_info(info.as_ref(), &mut reason) };
	Error::Closed {
		code,
		reason: reason.map(js::text).unwrap_or_default(),
	}
}

/// A browser `WebTransport` session, shared by reference: each wait takes `&self` and a
/// [`kio::Waiter`], so any number of tasks accept, open, and receive at once.
///
/// What a poll that is abandoned was waiting for is the next poll's, so no stream the peer
/// opened, stream the browser opened, or datagram is lost. Dropping the session closes it
/// with code 0, as does unloading the module.
#[derive(Debug)]
pub struct Session {
	protocol: Option<String>,
	accept_uni: Bridge<Reader<Js<ReadableStream>>>,
	accept_bi: Bridge<Reader<Js<WebTransportBidirectionalStream>>>,
	datagrams: Bridge<Reader<Bytes>>,
	/// The writer of the datagrams' writable, which a send writes through without waiting.
	outgoing: JsHandle,
	/// The stream an open asked the browser for, kept across a poll that is abandoned so the
	/// next open takes it.
	open_uni: Bridge<Option<JsPromise>>,
	open_bi: Bridge<Option<JsPromise>>,
	closed: Bridge<Closed>,
	/// Last, so the readers above release their locks before its drop closes the session.
	transport: Js<WebTransport>,
}

impl Session {
	/// Connect to `url`, an `https:` URL, as `new WebTransport(url, options)` does.
	///
	/// It fails with [`Error::Unsupported`] where the browser has no `WebTransport`, with
	/// [`Error::Refused`] where it refuses the URL or options, and with [`Error::Session`]
	/// where the handshake fails, as when the server's certificate is neither trusted nor
	/// one of [`Options::server_certificate_hashes`].
	pub fn connect(url: &Url, options: &Options) -> Connecting {
		let protocols: Vec<Slice<'_>> = (options.protocols.iter()).map(|p| p.as_str().into()).collect();
		let mut flags = 0;
		if options.allow_pooling {
			flags |= host::POOLING;
		}
		if options.require_unreliable {
			flags |= host::UNRELIABLE;
		}
		let congestion = match options.congestion_control {
			CongestionControl::Default => 0,
			CongestionControl::Throughput => 1,
			CongestionControl::LowLatency => 2,
		};
		let hashes = &options.server_certificate_hashes;
		let connect = host::Connect {
			url: url.as_str().into(),
			hashes: hashes.as_ptr(),
			hash_count: hashes.len(),
			protocols: protocols.as_ptr(),
			protocol_count: protocols.len(),
			flags,
			congestion,
		};
		let mut out = None;
		// SAFETY: `connect`, what it points to, and `out` outlive the call.
		let status = unsafe { host::webtransport_new(&connect, &mut out) };
		let state = match (status, out) {
			(0, Some(transport)) => {
				// SAFETY: status 0 hands over a new token of a `WebTransport`.
				let transport: Js<WebTransport> = unsafe { Js::from_raw(transport.into_raw()) };
				// SAFETY: the transport's handle keeps its token live across the call.
				let ready = JsPromise::new(unsafe { host::webtransport_ready(transport.as_ref()) });
				Connect::Handshake { transport, ready }
			}
			(1, Some(thrown)) => Connect::Failed(Error::Refused(js::reason(thrown))),
			(2, None) => Connect::Failed(Error::Unsupported("WebTransport")),
			_ => unreachable!("new WebTransport() hands Rust what it made or threw"),
		};
		Connecting { state }
	}

	/// The session of `transport`, which is ready.
	fn new(transport: Js<WebTransport>) -> Result<Self, Error> {
		let t = transport.as_ref();
		// SAFETY: the transport's handle keeps its token live across each call, and each
		// out-parameter outlives its call.
		let (uni, bi, protocol, closed) = unsafe {
			(
				host::webtransport_incoming(t, 0),
				host::webtransport_incoming(t, 1),
				host::webtransport_protocol(t),
				host::webtransport_closed(t),
			)
		};
		let mut datagrams = Datagrams {
			readable: None,
			writer: None,
		};
		// SAFETY: as above.
		unsafe { host::webtransport_datagrams(t, &mut datagrams) };
		let (Some(readable), Some(outgoing)) = (datagrams.readable, datagrams.writer) else {
			unreachable!("datagrams has a readable and a writable")
		};
		Ok(Self {
			protocol: protocol.map(js::text),
			accept_uni: Bridge::new(Reader::new(&uni)?),
			accept_bi: Bridge::new(Reader::new(&bi)?),
			datagrams: Bridge::new(Reader::new(&readable)?),
			outgoing,
			open_uni: Bridge::new(None),
			open_bi: Bridge::new(None),
			closed: Bridge::new(Closed::Watching(JsPromise::new(closed))),
			transport,
		})
	}

	/// The application protocol the server picked of [`Options::protocols`], if it picked one.
	pub fn protocol(&self) -> Option<&str> {
		self.protocol.as_deref()
	}

	/// The next unidirectional stream the peer opened, or why the session ended.
	pub fn poll_accept_uni(&self, waiter: &Waiter) -> Poll<Result<RecvStream, Error>> {
		match ready!(self.accept_uni.poll(waiter, |reader, cx| reader.poll_next(cx))) {
			Ok(Some(stream)) => Poll::Ready(RecvStream::new(&stream)),
			Ok(None) => self.poll_closed(waiter).map(Err),
			Err(error) => self.poll_ended(waiter, error.into()),
		}
	}

	/// The next unidirectional stream the peer opened, or why the session ended.
	pub async fn accept_uni(&self) -> Result<RecvStream, Error> {
		kio::wait(|waiter| self.poll_accept_uni(waiter)).await
	}

	/// The next bidirectional stream the peer opened, as its sending and receiving halves, or
	/// why the session ended.
	pub fn poll_accept_bi(&self, waiter: &Waiter) -> Poll<Result<(SendStream, RecvStream), Error>> {
		match ready!(self.accept_bi.poll(waiter, |reader, cx| reader.poll_next(cx))) {
			Ok(Some(stream)) => Poll::Ready(bidi(stream.as_ref())),
			Ok(None) => self.poll_closed(waiter).map(Err),
			Err(error) => self.poll_ended(waiter, error.into()),
		}
	}

	/// The next bidirectional stream the peer opened, or why the session ended.
	pub async fn accept_bi(&self) -> Result<(SendStream, RecvStream), Error> {
		kio::wait(|waiter| self.poll_accept_bi(waiter)).await
	}

	/// Open a unidirectional stream, once the browser does: it asks the browser to wait for
	/// the peer's stream credit, which a browser that does not wait refuses instead.
	pub fn poll_open_uni(&self, waiter: &Waiter) -> Poll<Result<SendStream, Error>> {
		let opened = ready!(self.open_uni.poll(waiter, |opening, cx| self.poll_open(opening, cx, 0)));
		Poll::Ready(opened.and_then(|stream| match stream.cast::<WritableStream>() {
			Ok(stream) => SendStream::new(stream),
			Err(_) => unreachable!("createUnidirectionalStream() resolves to a WritableStream"),
		}))
	}

	/// Open a unidirectional stream.
	pub async fn open_uni(&self) -> Result<SendStream, Error> {
		kio::wait(|waiter| self.poll_open_uni(waiter)).await
	}

	/// Open a bidirectional stream, as its sending and receiving halves, once the browser
	/// does, as [`Self::poll_open_uni`] does.
	pub fn poll_open_bi(&self, waiter: &Waiter) -> Poll<Result<(SendStream, RecvStream), Error>> {
		let opened = ready!(self.open_bi.poll(waiter, |opening, cx| self.poll_open(opening, cx, 1)));
		Poll::Ready(opened.and_then(|stream| bidi(stream.as_ref())))
	}

	/// Open a bidirectional stream.
	pub async fn open_bi(&self) -> Result<(SendStream, RecvStream), Error> {
		kio::wait(|waiter| self.poll_open_bi(waiter)).await
	}

	/// The stream the open in `opening` resolves to, starting one where none is in flight.
	fn poll_open(
		&self,
		opening: &mut Option<JsPromise>,
		cx: &mut Context<'_>,
		bi: u32,
	) -> Poll<Result<JsHandle, Error>> {
		let transport = &self.transport;
		let open = opening.get_or_insert_with(|| {
			// SAFETY: the transport's handle keeps its token live across the call.
			JsPromise::new(unsafe { host::webtransport_open(transport.as_ref(), bi) })
		});
		let settled = ready!(open.poll_settled(cx));
		*opening = None;
		// A closed session refuses with an `InvalidStateError`, where its close says more.
		Poll::Ready(settled.map_err(|reason| self.ended(Error::from_reason(reason))))
	}

	/// The next datagram, whole, or why the session ended.
	pub fn poll_recv_datagram(&self, waiter: &Waiter) -> Poll<Result<Bytes, Error>> {
		match ready!(self.datagrams.poll(waiter, |reader, cx| reader.poll_next(cx))) {
			Ok(Some(datagram)) => Poll::Ready(Ok(datagram)),
			Ok(None) => self.poll_closed(waiter).map(Err),
			Err(error) => self.poll_ended(waiter, error.into()),
		}
	}

	/// The next datagram, or why the session ended.
	pub async fn recv_datagram(&self) -> Result<Bytes, Error> {
		kio::wait(|waiter| self.poll_recv_datagram(waiter)).await
	}

	/// Send `data` as a datagram unless the browser holds [`DATAGRAM_BUFFER`] bytes of them
	/// unsent already: whether it queued it.
	///
	/// It never waits, so one past that is dropped, as the network may drop any datagram;
	/// the browser drops one larger than [`Self::max_datagram_size`], or one it queued too
	/// long, too.
	pub fn send_datagram(&self, data: &[u8]) -> Result<bool, Error> {
		let mut failed = None;
		// SAFETY: the writer's handle keeps its token live, and `data` is readable for its
		// length, across the call, which copies it; `failed` outlives it.
		let status = unsafe {
			host::webtransport_send_datagram(
				self.outgoing.as_ref(),
				data.as_ptr(),
				data.len(),
				DATAGRAM_BUFFER,
				&mut failed,
			)
		};
		match status {
			0 => Ok(true),
			1 => Ok(false),
			_ => Err(self.ended(failed.map_or(Error::Done, Error::from_reason))),
		}
	}

	/// The largest datagram the browser sends now, as `maxDatagramSize` says.
	pub fn max_datagram_size(&self) -> usize {
		// SAFETY: the transport's handle keeps its token live across the call.
		let size = unsafe { host::webtransport_max_datagram_size(self.transport.as_ref()) };
		// A u32 always fits a wasm32 usize, and a native one, where no session exists.
		size as usize
	}

	/// Close the session with `code` and `reason`, as `close()` does, failing every stream; a
	/// session closed already stays as it ended. The reason is cut to its longest prefix of
	/// whole characters within the 1024 bytes of UTF-8 the peer receives at most, which
	/// [`Self::poll_closed`] then reports.
	pub fn close(&self, code: u32, reason: &str) {
		let reason = cut(reason);
		// SAFETY: the transport's handle keeps its token live, and `reason` is readable for
		// its length, across the call.
		unsafe { host::webtransport_close(self.transport.as_ref(), code, reason.as_ptr(), reason.len()) }
	}

	/// Once the session ends: [`Error::Closed`] with the code and reason either side closed
	/// it with, or [`Error::Session`] where it failed.
	pub fn poll_closed(&self, waiter: &Waiter) -> Poll<Error> {
		self.closed.poll(waiter, |closed, cx| closed.poll(cx))
	}

	/// Once the session ends, why.
	pub async fn closed(&self) -> Error {
		kio::wait(|waiter| self.poll_closed(waiter)).await
	}

	/// What the browser reports of the session's connection, as `getStats()` does, or
	/// [`Error::Unsupported`] where it has no `getStats`, as Chromium has none.
	pub async fn stats(&self) -> Result<Stats, Error> {
		// SAFETY: the transport's handle keeps its token live across the call.
		let Some(promise) = (unsafe { host::webtransport_stats(self.transport.as_ref()) }) else {
			return Err(Error::Unsupported("getStats"));
		};
		let reported = JsPromise::new(promise).await;
		reported
			.map(|report| stats::read(&report))
			.map_err(|reason| self.ended(Error::from_reason(reason)))
	}

	/// `error`, a stream's or the incoming streams', or the session's end where that says why.
	fn poll_ended<T>(&self, waiter: &Waiter, error: Error) -> Poll<Result<T, Error>> {
		match error.is_session() {
			true => self.poll_closed(waiter).map(Err),
			false => Poll::Ready(Err(error)),
		}
	}

	/// The session's end, if it ended, which says why a call failed better than `error`.
	fn ended(&self, error: Error) -> Error {
		match self.poll_closed(&Waiter::noop()) {
			Poll::Ready(ended) => ended,
			Poll::Pending => error,
		}
	}
}

/// `reason`'s longest prefix of whole characters within [`REASON`] bytes.
pub(super) fn cut(reason: &str) -> &str {
	let mut end = reason.len().min(REASON);
	while !reason.is_char_boundary(end) {
		end = end.saturating_sub(1);
	}
	reason.get(..end).unwrap_or_default()
}

/// The halves of a `WebTransportBidirectionalStream`.
fn bidi(stream: JsRef<'_>) -> Result<(SendStream, RecvStream), Error> {
	let mut halves = Bidi {
		readable: None,
		writable: None,
	};
	// SAFETY: the stream's borrow keeps its token live across the call, and `halves` outlives it.
	unsafe { host::webtransport_bidi(stream, &mut halves) };
	let (Some(readable), Some(writable)) = (halves.readable, halves.writable) else {
		unreachable!("a bidirectional stream has a readable and a writable")
	};
	Ok((SendStream::new(writable)?, RecvStream::new(&readable)?))
}
