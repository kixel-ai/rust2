//! Browser `WebSocket`: whole binary and text messages to and from a server, such as the
//! frames `qmux` sends over one.
//!
//! [`WebSocket::connect`] opens a socket, which receives messages as `arraybuffer`s, each
//! whole. A send waits while the browser buffers more than [`Options::buffer`] bytes, as its
//! `bufferedAmount` says, since a socket has no other backpressure. Dropping the socket
//! closes it, as does unloading the module.

mod host;

use std::fmt;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use rust2_web_host::{JsHandle, JsPromise};
use rust2_web_streams::{Chunk, Reader, Reason};
use url::Url;

use crate::js::{self, Slice};

/// How [`WebSocket::connect`] connects.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Options {
	/// The subprotocols offered, most preferred first, of which the server picks one:
	/// [`WebSocket::protocol`].
	pub protocols: Vec<String>,
	/// How many bytes the browser may buffer to send before a send waits for it to send them,
	/// as `bufferedAmount` counts them. A message is sent whole however large, once fewer
	/// are buffered.
	pub buffer: usize,
}

impl Default for Options {
	fn default() -> Self {
		Self {
			protocols: Vec::new(),
			buffer: 64 * 1024,
		}
	}
}

/// A message received, whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
	/// A binary message.
	Binary(Bytes),
	/// A text message.
	Text(String),
}

/// How a socket closed, as its `close` event says.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Close {
	/// The close code: 1006 where the connection failed or broke without a close, as the
	/// standard says, though Deno says 0.
	pub code: u16,
	/// The close reason.
	pub reason: String,
	/// Whether both sides closed it with a close handshake.
	pub clean: bool,
}

/// Why a socket refused a call or ended.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
	/// The runtime has no `WebSocket`.
	Unsupported,
	/// The browser refused the call: `new WebSocket()` a URL or subprotocols, with a
	/// `SyntaxError`, or [`WebSocket::close`] a code or reason, with an `InvalidAccessError`
	/// or a `SyntaxError`.
	Refused(Reason),
	/// The socket closed, before it opened or without a clean close, as it says.
	Closed(Close),
	/// This side is closing the socket or closed it, so it sends nothing more.
	Done,
	/// Anything else the messages failed with, as a stream classifies it.
	Other(rust2_web_streams::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Unsupported => f.write_str("the runtime has no WebSocket"),
			Self::Refused(reason) => write!(f, "WebSocket refused: {}", reason.message()),
			Self::Closed(close) => write!(f, "the socket closed with {}: {}", close.code, close.reason),
			Self::Done => f.write_str("the socket is closing"),
			Self::Other(error) => error.fmt(f),
		}
	}
}

impl std::error::Error for Error {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		match self {
			Self::Other(error) => Some(error),
			_ => None,
		}
	}
}

/// The `close` event's [`Close`].
fn close_info(event: &JsHandle) -> Close {
	let mut reason = None;
	// SAFETY: the event's handle keeps its token live across the call, and `reason` outlives it.
	let info = unsafe { host::websocket_close_info(event.as_ref(), &mut reason) };
	Close {
		code: (info & 0xffff) as u16,
		reason: reason.map(js::text).unwrap_or_default(),
		clean: info & host::CLEAN != 0,
	}
}

/// A socket connecting, as [`WebSocket::connect`] starts it: a future of the socket once it
/// opens, or why it failed. Dropping it before then closes the socket.
#[derive(Debug)]
pub struct Connecting {
	state: Connect,
}

#[derive(Debug)]
enum Connect {
	Failed(Error),
	Opening {
		socket: JsHandle,
		opened: JsPromise,
		buffer: usize,
	},
	Done,
}

impl Connecting {
	/// Poll it, as [`Future::poll`] does without pinning it.
	///
	/// # Panics
	/// Polled again once it finished.
	pub fn poll_connected(&mut self, cx: &mut Context<'_>) -> Poll<Result<WebSocket, Error>> {
		if let Connect::Opening { opened, .. } = &mut self.state
			&& let Err(event) = ready!(opened.poll_settled(cx))
		{
			self.state = Connect::Done;
			return Poll::Ready(Err(Error::Closed(close_info(&event))));
		}
		match std::mem::replace(&mut self.state, Connect::Done) {
			Connect::Failed(error) => Poll::Ready(Err(error)),
			Connect::Opening { socket, buffer, .. } => Poll::Ready(WebSocket::new(socket, buffer)),
			#[expect(clippy::panic, reason = "a future polled after it finished, which Future allows")]
			Connect::Done => panic!("a Connecting is polled after it finished"),
		}
	}
}

impl Future for Connecting {
	type Output = Result<WebSocket, Error>;

	fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
		self.get_mut().poll_connected(cx)
	}
}

/// How the socket closed, once it has, kept for each wait after.
#[derive(Debug)]
enum Closed {
	Watching(JsPromise),
	Ended(Close),
}

/// A browser `WebSocket`, open, sending and receiving whole messages.
///
/// A receive in flight outlives a poll that is abandoned, so the message it resolves to is the
/// next poll's, and a send leaves its message untouched until a poll sends it. Dropping it
/// closes it, as does unloading the module.
#[derive(Debug)]
pub struct WebSocket {
	messages: Reader<JsHandle>,
	protocol: Option<String>,
	buffer: usize,
	/// The wait for the browser to buffer no more than [`Self::buffer`] bytes, kept across a
	/// poll that is abandoned.
	draining: Option<JsPromise>,
	closed: Closed,
	/// Last, so the reader above releases its lock before its drop closes the socket.
	socket: JsHandle,
}

impl WebSocket {
	/// Connect to `url`, a `ws:`, `wss:`, `http:`, or `https:` URL, as `new WebSocket(url,
	/// protocols)` does.
	///
	/// It fails with [`Error::Unsupported`] where the runtime has no `WebSocket`, with
	/// [`Error::Refused`] where it refuses the URL or subprotocols, and with
	/// [`Error::Closed`] where the socket closes before it opens, as when the server refuses
	/// the handshake.
	pub fn connect(url: &Url, options: &Options) -> Connecting {
		let protocols: Vec<Slice<'_>> = (options.protocols.iter()).map(|p| p.as_str().into()).collect();
		let open = host::Open {
			url: url.as_str().into(),
			protocols: protocols.as_ptr(),
			protocol_count: protocols.len(),
		};
		let mut out = None;
		// SAFETY: `open`, what it points to, and `out` outlive the call.
		let status = unsafe { host::websocket_new(&open, &mut out) };
		let state = match (status, out) {
			(0, Some(socket)) => {
				// SAFETY: the socket's handle keeps its token live across the call.
				let opened = JsPromise::new(unsafe { host::websocket_opened(socket.as_ref()) });
				Connect::Opening {
					socket,
					opened,
					buffer: options.buffer,
				}
			}
			(1, Some(thrown)) => Connect::Failed(Error::Refused(js::reason(thrown))),
			(2, None) => Connect::Failed(Error::Unsupported),
			_ => unreachable!("new WebSocket() hands Rust what it made or threw"),
		};
		Connecting { state }
	}

	fn new(socket: JsHandle, buffer: usize) -> Result<Self, Error> {
		// SAFETY: the socket's handle keeps its token live across each call.
		let (messages, protocol, closed) = unsafe {
			(
				host::websocket_messages(socket.as_ref()),
				host::websocket_protocol(socket.as_ref()),
				host::websocket_closed(socket.as_ref()),
			)
		};
		Ok(Self {
			messages: Reader::new(&messages)?,
			protocol: protocol.map(js::text),
			buffer,
			draining: None,
			closed: Closed::Watching(JsPromise::new(closed)),
			socket,
		})
	}

	/// The subprotocol the server picked of [`Options::protocols`], if it picked one.
	pub fn protocol(&self) -> Option<&str> {
		self.protocol.as_deref()
	}

	/// The next message, whole, or `None` once the socket closed cleanly after it; it fails
	/// with [`Error::Closed`] where the socket closed otherwise.
	pub fn poll_recv(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<Message>, Error>> {
		let message = match ready!(self.messages.poll_next(cx)) {
			Ok(Some(message)) => message,
			// The messages end, each that arrived first read, as the socket closes, however.
			Ok(None) | Err(_) => {
				return self.poll_closed(cx).map(|close| match close.clean {
					true => Ok(None),
					false => Err(Error::Closed(close)),
				});
			}
		};
		let text = match Bytes::from_chunk(message) {
			Ok(binary) => return Poll::Ready(Ok(Some(Message::Binary(binary)))),
			Err(text) => text,
		};
		// SAFETY: the message's handle keeps its token live across the call.
		match unsafe { host::websocket_text(text.as_ref()) } {
			Some(utf8) => Poll::Ready(Ok(Some(Message::Text(js::text(utf8))))),
			None => unreachable!("a socket's message is binary or text"),
		}
	}

	/// The next message, or `None` once the socket closed cleanly.
	pub async fn recv(&mut self) -> Result<Option<Message>, Error> {
		poll_fn(|cx| self.poll_recv(cx)).await
	}

	/// Send `data` as a binary message once the browser buffers few enough bytes; it fails
	/// with [`Error::Done`] once the socket is closing.
	pub fn poll_send(&mut self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<(), Error>> {
		self.poll_send_as(cx, data, false)
	}

	/// Send `data` as a binary message.
	pub async fn send(&mut self, data: &[u8]) -> Result<(), Error> {
		poll_fn(|cx| self.poll_send(cx, data)).await
	}

	/// Send `text` as a text message once the browser buffers few enough bytes, as
	/// [`Self::poll_send`] does.
	pub fn poll_send_text(&mut self, cx: &mut Context<'_>, text: &str) -> Poll<Result<(), Error>> {
		self.poll_send_as(cx, text.as_bytes(), true)
	}

	/// Send `text` as a text message.
	pub async fn send_text(&mut self, text: &str) -> Result<(), Error> {
		poll_fn(|cx| self.poll_send_text(cx, text)).await
	}

	fn poll_send_as(&mut self, cx: &mut Context<'_>, data: &[u8], text: bool) -> Poll<Result<(), Error>> {
		ready!(self.poll_ready(cx))?;
		// SAFETY: the socket's handle keeps its token live, and `data` is readable for its
		// length, across the call, which copies it.
		let sent = unsafe { host::websocket_send(self.socket.as_ref(), data.as_ptr(), data.len(), text.into()) };
		Poll::Ready(match sent {
			0 => Ok(()),
			_ => Err(Error::Done),
		})
	}

	/// Once the browser buffers no more than [`Options::buffer`] bytes, so a send sends at
	/// once; it fails with [`Error::Done`] once the socket is closing. The browser says
	/// nothing as its buffer drains, so a timer looks every millisecond or so meanwhile.
	pub fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
		let draining = match &mut self.draining {
			Some(draining) => draining,
			// SAFETY: the socket's handle keeps its token live across the call.
			None => match unsafe { host::websocket_drained(self.socket.as_ref(), self.buffer as f64) } {
				None => return Poll::Ready(Ok(())),
				Some(promise) => self.draining.insert(JsPromise::new(promise)),
			},
		};
		let drained = ready!(draining.poll_settled(cx));
		self.draining = None;
		// It rejects only once the socket is closing, whose buffer never drains.
		Poll::Ready(drained.map(drop).map_err(|_| Error::Done))
	}

	/// Close the socket with `code` and `reason`, as `close(code, reason)` does: the code is
	/// 1000 or from 3000 to 4999, and the reason at most 123 bytes of UTF-8, which the browser
	/// refuses otherwise with [`Error::Refused`]. A socket closing already stays as it is.
	pub fn close(&mut self, code: u16, reason: &str) -> Result<(), Error> {
		let mut thrown = None;
		// SAFETY: the socket's handle keeps its token live, and `reason` is readable for its
		// length, across the call; `thrown` outlives it.
		let status = unsafe {
			host::websocket_close(
				self.socket.as_ref(),
				code.into(),
				reason.as_ptr(),
				reason.len(),
				&mut thrown,
			)
		};
		match (status, thrown) {
			(0, None) => Ok(()),
			(_, Some(thrown)) => Err(Error::Refused(js::reason(thrown))),
			(_, None) => unreachable!("close() hands Rust what it threw"),
		}
	}

	/// Once the socket closed, how.
	pub fn poll_closed(&mut self, cx: &mut Context<'_>) -> Poll<Close> {
		let close = match &mut self.closed {
			Closed::Ended(close) => return Poll::Ready(close.clone()),
			Closed::Watching(closed) => match ready!(closed.poll_settled(cx)) {
				Ok(event) => close_info(&event),
				Err(_) => unreachable!("a socket's closed resolves with its close event"),
			},
		};
		self.closed = Closed::Ended(close.clone());
		Poll::Ready(close)
	}

	/// Once the socket closed, how.
	pub async fn closed(&mut self) -> Close {
		poll_fn(|cx| self.poll_closed(cx)).await
	}
}

impl From<rust2_web_streams::Error> for Error {
	fn from(error: rust2_web_streams::Error) -> Self {
		Self::Other(error)
	}
}
