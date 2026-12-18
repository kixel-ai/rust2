//! Browser WebTransport, WebSocket, and fetch a crate reaches through rust2-web-transport,
//! which tests/transport.ts drives against loopback servers: each call's outcome, or what it
//! failed with, as a string the script compares.

use std::time::Duration;

use rust2_web_transport::web_transport::{self, RecvStream};
use rust2_web_transport::{fetch, web_socket};
use url::Url;

fn parsed(url: &str) -> Result<Url, String> {
	Url::parse(url).map_err(|e| format!("url: {e}"))
}

/// What a session's call failed with: its variant and what the script checks of it.
fn said(error: web_transport::Error) -> String {
	use web_transport::Error;
	match error {
		Error::Unsupported(what) => format!("unsupported {what}"),
		Error::Refused(reason) => format!("refused {}", reason.message()),
		Error::Closed { code, reason } => format!("closed {code} {reason}"),
		Error::Session(reason) => format!("session {}", reason.message()),
		Error::Stream { code: Some(code), .. } => format!("stream {code}"),
		Error::Stream { code: None, .. } => "stream".to_string(),
		Error::Done => "done".to_string(),
		Error::Other(error) => format!("other {error}"),
		other => format!("unknown {other}"),
	}
}

/// Every byte `stream` yields, to its end.
async fn read_all(stream: &mut RecvStream) -> Result<Vec<u8>, String> {
	let mut all = Vec::new();
	while let Some(chunk) = stream.read_chunk(usize::MAX).await.map_err(said)? {
		all.extend_from_slice(&chunk);
	}
	Ok(all)
}

/// A session to the loopback WebTransport server, shared by each call.
pub struct Session {
	session: web_transport::Session,
}

/// Connect to `url`, pinning the certificate whose SHA-256 is `hash` unless it is empty, and
/// offering `protocols`.
pub async fn connect(url: String, hash: Vec<u8>, protocols: Vec<String>) -> Result<Session, String> {
	let mut options = web_transport::Options::default();
	if !hash.is_empty() {
		let hash = <[u8; 32]>::try_from(hash.as_slice()).map_err(|_| "a hash of 32 bytes".to_string())?;
		options.server_certificate_hashes.push(hash);
	}
	options.protocols = protocols;
	let session = web_transport::Session::connect(&parsed(&url)?, &options)
		.await
		.map_err(said)?;
	Ok(Session { session })
}

impl Session {
	/// The subprotocol the server picked, if any.
	pub fn protocol(&self) -> Option<String> {
		self.session.protocol().map(str::to_string)
	}

	/// Open a bidirectional stream, send `data`, written `parts` at a time, and finish it,
	/// then read the reply to its end.
	pub async fn request(&self, data: Vec<u8>, parts: u32) -> Result<Vec<u8>, String> {
		let (mut send, mut recv) = self.session.open_bi().await.map_err(said)?;
		for part in data.chunks(data.len().div_ceil(parts.max(1) as usize).max(1)) {
			send.write(part).await.map_err(said)?;
		}
		send.finish().map_err(said)?;
		let reply = read_all(&mut recv).await?;
		send.closed().await.map_err(said)?;
		Ok(reply)
	}

	/// Send `data` on a unidirectional stream, and finish it.
	pub async fn send_uni(&self, data: Vec<u8>) -> Result<(), String> {
		let mut send = self.session.open_uni().await.map_err(said)?;
		send.write(&data).await.map_err(said)?;
		send.finish().map_err(said)?;
		send.closed().await.map_err(said)
	}

	/// What the next unidirectional stream the server opens carries.
	pub async fn accept_uni(&self) -> Result<Vec<u8>, String> {
		let mut recv = self.session.accept_uni().await.map_err(said)?;
		read_all(&mut recv).await
	}

	/// What the next bidirectional stream the server opens carries, answering `reply` there.
	pub async fn accept_bi(&self, reply: Vec<u8>) -> Result<Vec<u8>, String> {
		let (mut send, mut recv) = self.session.accept_bi().await.map_err(said)?;
		let got = read_all(&mut recv).await?;
		send.write(&reply).await.map_err(said)?;
		send.finish().map_err(said)?;
		Ok(got)
	}

	/// Send `command` on a bidirectional stream and finish it: what reading the reply failed
	/// with, and what `closed` says, or `end` once it read the reply whole.
	pub async fn read_error(&self, command: Vec<u8>) -> Result<String, String> {
		let (mut send, mut recv) = self.session.open_bi().await.map_err(said)?;
		send.write(&command).await.map_err(said)?;
		send.finish().map_err(said)?;
		Ok(match read_all(&mut recv).await {
			Ok(_) => "end".to_string(),
			Err(error) => format!("{error} {:?}", recv.closed().await.err().map(said)),
		})
	}

	/// Send `command` on a bidirectional stream, unfinished: what `closed` says once the
	/// stream fails, and what a write after fails with. Nothing else is in flight as it
	/// fails, since Chromium errors a stream a stop reaches mid-write with a `NetworkError`
	/// that carries no code.
	pub async fn write_error(&self, command: Vec<u8>) -> Result<String, String> {
		let (mut send, _recv) = self.session.open_bi().await.map_err(said)?;
		send.write(&command).await.map_err(said)?;
		let closed = send.closed().await.err().map(said);
		let write = send.write(b"after").await.err().map(said);
		Ok(format!("{closed:?} {write:?}"))
	}

	/// Send `data` on a unidirectional stream, then reset it with `code`.
	pub async fn reset(&self, data: Vec<u8>, code: u8) -> Result<String, String> {
		let mut send = self.session.open_uni().await.map_err(said)?;
		send.write(&data).await.map_err(said)?;
		send.reset(code);
		let write = send.write(b"after").await.err().map(said);
		Ok(format!("{write:?} {:?}", send.closed().await.err().map(said)))
	}

	/// Send `data` on a unidirectional stream, then drop it unfinished.
	pub async fn abandon(&self, data: Vec<u8>) -> Result<(), String> {
		let mut send = self.session.open_uni().await.map_err(said)?;
		send.write(&data).await.map_err(said)
	}

	/// Send `command` on a bidirectional stream and finish it, then stop its reply with `code`.
	pub async fn stop(&self, command: Vec<u8>, code: u8) -> Result<String, String> {
		let (mut send, mut recv) = self.session.open_bi().await.map_err(said)?;
		send.write(&command).await.map_err(said)?;
		send.finish().map_err(said)?;
		recv.stop(code);
		Ok(format!("{:?}", recv.read_chunk(1).await.err().map(said)))
	}

	/// Set a new stream's priority to `order`: `ok`, or what it failed with.
	pub async fn priority(&self, order: i64) -> Result<String, String> {
		let mut send = self.session.open_uni().await.map_err(said)?;
		Ok(match send.set_priority(order) {
			Ok(()) => "ok".to_string(),
			Err(error) => said(error),
		})
	}

	/// Send `data` as a datagram: whether the browser queued it.
	pub fn send_datagram(&self, data: Vec<u8>) -> Result<bool, String> {
		self.session.send_datagram(&data).map_err(said)
	}

	/// Send `n` datagrams of `data` at once: how many the browser queued.
	pub fn send_datagrams(&self, data: Vec<u8>, n: u32) -> Result<u32, String> {
		let mut queued = 0;
		for _ in 0..n {
			queued += u32::from(self.session.send_datagram(&data).map_err(said)?);
		}
		Ok(queued)
	}

	/// The next datagram.
	pub async fn recv_datagram(&self) -> Result<Vec<u8>, String> {
		Ok(self.session.recv_datagram().await.map_err(said)?.to_vec())
	}

	/// The largest datagram the browser sends now.
	pub fn max_datagram_size(&self) -> u32 {
		self.session.max_datagram_size() as u32
	}

	/// Which fields the browser reports of the connection, or what it failed with.
	pub async fn stats(&self) -> String {
		match self.session.stats().await {
			Ok(stats) => {
				let sent = stats.bytes_sent.is_some_and(|n| n > 0);
				let received = stats.packets_received.is_some_and(|n| n > 0);
				let rtt = stats.smoothed_rtt.is_some_and(|rtt| rtt > Duration::ZERO);
				format!("sent {sent} received {received} rtt {rtt}")
			}
			Err(error) => said(error),
		}
	}

	/// Open a bidirectional stream: whether it opened, or what it failed with.
	pub async fn open(&self) -> String {
		match self.session.open_bi().await {
			Ok(_) => "opened".to_string(),
			Err(error) => said(error),
		}
	}

	/// The next bidirectional stream the server opens, or what accepting it failed with.
	pub async fn accept(&self) -> String {
		match self.session.accept_bi().await {
			Ok(_) => "accepted".to_string(),
			Err(error) => said(error),
		}
	}

	/// Close the session with `code` and `reason`.
	pub fn close(&self, code: u32, reason: String) {
		self.session.close(code, &reason);
	}

	/// Once the session ended, how.
	pub async fn closed(&self) -> String {
		said(self.session.closed().await)
	}
}

/// What a socket's call failed with: its variant and what the script checks of it.
fn socket_said(error: web_socket::Error) -> String {
	use web_socket::Error;
	match error {
		Error::Unsupported => "unsupported".to_string(),
		Error::Refused(reason) => format!("refused {}", reason.message()),
		Error::Closed(close) => format!("closed {}", shown(&close)),
		Error::Done => "done".to_string(),
		Error::Other(error) => format!("other {error}"),
		other => format!("unknown {other}"),
	}
}

fn shown(close: &web_socket::Close) -> String {
	format!(
		"{} {} {}",
		close.code,
		close.reason,
		if close.clean { "clean" } else { "unclean" }
	)
}

/// A socket to the loopback server.
pub struct Socket {
	socket: web_socket::WebSocket,
}

/// Connect to `url`, offering `protocols`, sending while the browser buffers at most
/// `buffer` bytes.
pub async fn socket(url: String, protocols: Vec<String>, buffer: u32) -> Result<Socket, String> {
	let mut options = web_socket::Options::default();
	options.protocols = protocols;
	options.buffer = buffer as usize;
	let socket = web_socket::WebSocket::connect(&parsed(&url)?, &options)
		.await
		.map_err(socket_said)?;
	Ok(Socket { socket })
}

impl Socket {
	/// The subprotocol the server picked, if any.
	pub fn protocol(&self) -> Option<String> {
		self.socket.protocol().map(str::to_string)
	}

	/// Send `data` as a binary message.
	pub async fn send(&mut self, data: Vec<u8>) -> Result<(), String> {
		self.socket.send(&data).await.map_err(socket_said)
	}

	/// Send `text` as a text message.
	pub async fn send_text(&mut self, text: String) -> Result<(), String> {
		self.socket.send_text(&text).await.map_err(socket_said)
	}

	/// Whether a send of `data` sends it at once: `sent`, `waits` while the browser buffers
	/// too much, or what it failed with.
	pub fn send_now(&mut self, data: Vec<u8>) -> String {
		match self
			.socket
			.poll_send(&mut std::task::Context::from_waker(std::task::Waker::noop()), &data)
		{
			std::task::Poll::Ready(Ok(())) => "sent".to_string(),
			std::task::Poll::Ready(Err(error)) => socket_said(error),
			std::task::Poll::Pending => "waits".to_string(),
		}
	}

	/// The next message, as `binary`, its length, and its bytes' sum, or `text` and the
	/// text, or `end` once the socket closed cleanly.
	pub async fn recv(&mut self) -> Result<String, String> {
		Ok(match self.socket.recv().await.map_err(socket_said)? {
			Some(web_socket::Message::Binary(data)) => {
				let sum = data
					.iter()
					.fold(0u32, |sum, b| sum.wrapping_mul(31).wrapping_add(u32::from(*b)));
				format!("binary {} {sum}", data.len())
			}
			Some(web_socket::Message::Text(text)) => format!("text {text}"),
			None => "end".to_string(),
		})
	}

	/// Close the socket with `code` and `reason`.
	pub fn close(&mut self, code: u16, reason: String) -> Result<(), String> {
		self.socket.close(code, &reason).map_err(socket_said)
	}

	/// Once the socket closed, how.
	pub async fn closed(&mut self) -> String {
		shown(&self.socket.closed().await)
	}
}

/// A response, as `fetch` read it.
pub struct Reply {
	response: http::Response<bytes::Bytes>,
}

impl Reply {
	/// Its status.
	pub fn status(&self) -> u16 {
		self.response.status().as_u16()
	}

	/// The bytes of each value of its header `name`, in order.
	pub fn header(&self, name: String) -> Vec<Vec<u8>> {
		(self.response.headers().get_all(name.as_str()).iter())
			.map(|value| value.as_bytes().to_vec())
			.collect()
	}

	/// Its body.
	pub fn body(&self) -> Vec<u8> {
		self.response.body().to_vec()
	}
}

/// What a request failed with: its variant and what the script checks of it.
fn fetch_said(error: fetch::Error) -> String {
	use fetch::Error;
	match error {
		Error::Unsupported => "unsupported".to_string(),
		Error::Refused(reason) => format!("refused {}", reason.message()),
		Error::Forbidden(name) => format!("forbidden {name}"),
		Error::Failed(reason) => format!("failed {}", reason.message()),
		Error::Response(what) => format!("response {what}"),
		other => format!("unknown {other}"),
	}
}

/// Send `method` to `url` with `body` and each header of `headers`, a name and its value's
/// bytes after the first `: `.
pub async fn request(url: String, method: String, headers: Vec<Vec<u8>>, body: Vec<u8>) -> Result<Reply, String> {
	let mut request = http::Request::builder().method(method.as_str()).uri(url.as_str());
	for header in &headers {
		let at = (header.windows(2).position(|w| w == b": ")).ok_or("a header of a name and a value")?;
		let (name, value) = header.split_at(at);
		request = request.header(name, value.get(2..).unwrap_or_default());
	}
	let request = request.body(body).map_err(|e| format!("request: {e}"))?;
	let response = fetch::fetch(&request).await.map_err(fetch_said)?;
	Ok(Reply { response })
}
