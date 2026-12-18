//! JavaScript objects and promises a crate holds through rust2-web-host, which the web
//! binding passes and returns by token: each checked against its class as it crosses in,
//! released or closed as Rust drops it, and a promise awaited as a cancel-safe future on the
//! module's own clock. Streams it reads and writes through rust2-web-streams.

use std::sync::Mutex;
use std::time::Duration;

use rust2_web_host::{Js, JsHandle, JsPromise, Promise, ReadableStream, WritableStream};
use rust2_web_streams::{ByteReader, Reader, Writer};

use crate::class::{Frame, Item};

/// The script's classes, which no binding exports.
mod class {
	rust2_web_host::class! {
		/// A plain object of the script's own, which the collector takes once nothing holds it.
		pub Item,
	}

	/// A media object of the script's own, which `close()` frees, as a `VideoFrame`'s does.
	pub enum Frame {}

	impl rust2_web_host::Class for Frame {
		const NAME: &'static str = "Frame";
		const CLOSE: bool = true;
	}
}

/// The stream back, as JavaScript passed it.
pub fn echo(stream: Js<ReadableStream>) -> Js<ReadableStream> {
	stream
}

/// A handle of its own to the stream JavaScript lent.
pub fn copy(stream: &Js<ReadableStream>) -> Js<ReadableStream> {
	stream.clone()
}

/// Whether the stream JavaScript lent is also a `WritableStream`, as the module asks it.
pub fn writable(stream: &Js<ReadableStream>) -> bool {
	stream.as_ref().is::<WritableStream>()
}

/// The items [`hold`] keeps.
static HELD: Mutex<Vec<Js<Item>>> = Mutex::new(Vec::new());

/// Keep `item` until [`release`]: how many it keeps.
pub fn hold(item: Js<Item>) -> u32 {
	let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
	held.push(item);
	held.len() as u32
}

/// Drop each item [`hold`] kept, which frees its token.
pub fn release() {
	HELD.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Whether the item JavaScript lent is an `Item`, as the module asks it.
pub fn lend(item: &Js<Item>) -> bool {
	item.as_ref().is::<Item>()
}

/// Drop `frame`, which closes it.
pub fn close(frame: Js<Frame>) {
	drop(frame);
}

/// A frame of its own, which the lent one's `clone()` makes, leaving the lent one open.
pub fn duplicate(frame: &Js<Frame>) -> Js<Frame> {
	frame.clone()
}

/// Whether `promise` fulfilled, once it settles.
pub async fn fulfilled(promise: Js<Promise>) -> bool {
	JsPromise::new(promise).await.is_ok()
}

/// The stream `promise` resolves to.
pub async fn resolved(promise: Js<Promise>) -> Result<Js<ReadableStream>, String> {
	match JsPromise::new(promise).await {
		Ok(value) => value.cast().map_err(|_| "it resolved to no ReadableStream".to_string()),
		Err(_) => Err("it rejected".to_string()),
	}
}

/// Whether `promise` settled within `timeout` on the module's clock, whose deadline drops
/// the watch first otherwise.
pub async fn within(timeout: Duration, promise: Js<Promise>) -> bool {
	kio::clock::timeout(timeout, JsPromise::new(promise)).await.is_ok()
}

/// Whether `promise` fulfilled, watched twice, once dropped before it settles: the call it
/// may be serves the watch that remains.
pub async fn outlived(promise: Js<Promise>) -> bool {
	let kept = JsPromise::new(promise.clone());
	drop(JsPromise::new(promise));
	kept.await.is_ok()
}

/// Wait `duration`, as a promise a watch may cancel.
pub async fn sleep(duration: Duration) {
	kio::clock::sleep(duration).await;
}

/// Frames JavaScript gave Rust, kept until it drops, and handles of frames it lent, which
/// never close them.
#[derive(Default)]
pub struct Frames {
	kept: Vec<Js<Frame>>,
	handles: Vec<JsHandle>,
}

impl Frames {
	/// None yet.
	pub fn new() -> Self {
		Self::default()
	}

	/// Keep `frame`: how many it keeps. A call Rust's checks refuse, as while [`Self::wait`]
	/// borrows these, leaves `frame` open, its caller's.
	pub fn keep(&mut self, frame: Js<Frame>) -> u32 {
		self.kept.push(frame);
		self.kept.len() as u32
	}

	/// Keep a frame of its own, which the lent one's `clone()` makes: how many it keeps.
	pub fn keep_clone(&mut self, frame: &Js<Frame>) -> u32 {
		self.kept.push(frame.clone());
		self.kept.len() as u32
	}

	/// Keep a handle of the lent frame, which never closes it, as the frame stays the caller's.
	pub fn keep_handle(&mut self, frame: &Js<Frame>) {
		self.handles.push(frame.as_ref().to_owned());
	}

	/// Keep the frame `promise` resolves to, as Rust owns what it casts to a `Frame`: whether it
	/// resolved to one.
	pub async fn adopt(&mut self, promise: Js<Promise>) -> bool {
		let Ok(value) = JsPromise::new(promise).await else {
			return false;
		};
		match value.cast::<Frame>() {
			Ok(frame) => {
				self.kept.push(frame);
				true
			}
			Err(_) => false,
		}
	}

	/// Whether `promise` fulfilled, once it settles, borrowing these until then.
	pub async fn wait(&self, promise: Js<Promise>) -> bool {
		JsPromise::new(promise).await.is_ok()
	}
}

/// What a stream failed with, as `streams.ts` checks it: its class, and what it says.
fn said(error: rust2_web_streams::Error) -> String {
	use rust2_web_streams::Error;
	match error {
		Error::Type(reason) => format!("type: {}", reason.message()),
		Error::Abort(reason) => format!("abort: {}", reason.message()),
		Error::Stream {
			code: Some(code),
			reason,
		} => format!("stream {code}: {}", reason.message()),
		Error::Stream { code: None, reason } => format!("stream: {}", reason.message()),
		Error::Session(reason) => format!("session: {}", reason.message()),
		Error::Other(reason) => format!("other: {}", reason.message()),
		Error::Chunk { expected, .. } => format!("chunk: no {expected}"),
		Error::Closed => "closed".to_string(),
		other => format!("unknown: {other}"),
	}
}

/// Every byte `stream` yields, read into a buffer of `max` bytes at a time.
pub async fn read_all(stream: Js<ReadableStream>, max: u32) -> Result<Vec<u8>, String> {
	let mut reader = ByteReader::new(&stream).map_err(said)?;
	let mut all = Vec::new();
	let mut buf = vec![0; max as usize];
	while let Some(n) = reader.read(&mut buf).await.map_err(said)? {
		all.extend_from_slice(&buf[..n]);
	}
	Ok(all)
}

/// The length of each chunk `stream` yields, each whole, as a datagram is.
pub async fn chunk_lengths(stream: Js<ReadableStream>) -> Result<Vec<u32>, String> {
	let mut reader = Reader::<bytes::Bytes>::new(&stream).map_err(said)?;
	let mut lengths = Vec::new();
	while let Some(chunk) = reader.next().await.map_err(said)? {
		lengths.push(chunk.len() as u32);
	}
	Ok(lengths)
}

/// How many items `stream` yields, each an `Item`.
pub async fn count_items(stream: Js<ReadableStream>) -> Result<u32, String> {
	let mut reader = Reader::<Js<Item>>::new(&stream).map_err(said)?;
	let mut n = 0;
	while reader.next().await.map_err(said)?.is_some() {
		n += 1;
	}
	Ok(n)
}

/// The item `stream` failed with, the same object, which a read returns as its reason.
pub async fn failed_with(stream: Js<ReadableStream>) -> Result<Js<Item>, String> {
	let mut reader = Reader::<JsHandle>::new(&stream).map_err(said)?;
	loop {
		match reader.next().await {
			Ok(Some(_)) => {}
			Ok(None) => return Err("the stream ended".to_string()),
			Err(error) => {
				let Some(reason) = error.reason() else {
					return Err(said(error));
				};
				return (reason.value().clone().cast()).map_err(|_| "it failed with no Item".to_string());
			}
		}
	}
}

/// Write `data` to `stream` in chunks of at most `chunk` bytes, then close it.
pub async fn write_all(stream: Js<WritableStream>, data: Vec<u8>, chunk: u32) -> Result<(), String> {
	let mut writer = Writer::new(&stream).map_err(said)?;
	for part in data.chunks(chunk as usize) {
		writer.write(part).await.map_err(said)?;
	}
	writer.close().await.map_err(said)
}

/// Write `item` to `stream` `n` times, then close it.
pub async fn write_items(stream: Js<WritableStream>, item: Js<Item>, n: u32) -> Result<(), String> {
	let mut writer = Writer::new(&stream).map_err(said)?;
	for _ in 0..n {
		writer.write_value(item.as_ref()).await.map_err(said)?;
	}
	writer.close().await.map_err(said)
}

/// A stream of bytes JavaScript reads through Rust across calls, whose drop cancels it.
pub struct Chunks {
	reader: ByteReader,
}

impl Chunks {
	/// Lock `stream` to a reader.
	pub fn new(stream: Js<ReadableStream>) -> Result<Self, String> {
		Ok(Self {
			reader: ByteReader::new(&stream).map_err(said)?,
		})
	}

	/// The next bytes, at most `max`, or none once the stream is done, polled through a
	/// `kio::Waiter` as kio's own poll functions are. A call cancelled before it resolves
	/// leaves its read in flight for the next.
	pub async fn read(&mut self, max: u32) -> Result<Option<Vec<u8>>, String> {
		let reader = &mut self.reader;
		let chunk = kio::wait(|waiter: &kio::Waiter| reader.poll_read_chunk(&mut waiter.context(), max as usize)).await;
		Ok(chunk.map_err(said)?.map(Vec::from))
	}

	/// Once the stream closes.
	pub async fn closed(&mut self) -> Result<(), String> {
		self.reader.closed().await.map_err(said)
	}

	/// Cancel the stream with `reason`, as dropping it does with none.
	pub fn cancel(self, reason: Js<Item>) {
		self.reader.cancel(Some(reason.as_ref()));
	}
}

/// A stream JavaScript writes bytes to through Rust across calls, whose drop closes it.
pub struct Sink {
	writer: Writer,
}

impl Sink {
	/// Lock `stream` to a writer.
	pub fn new(stream: Js<WritableStream>) -> Result<Self, String> {
		Ok(Self {
			writer: Writer::new(&stream).map_err(said)?,
		})
	}

	/// Write `data` once the stream is ready.
	pub async fn write(&mut self, data: Vec<u8>) -> Result<(), String> {
		self.writer.write(&data).await.map_err(said)
	}

	/// Close the stream once it wrote every chunk.
	pub async fn close(&mut self) -> Result<(), String> {
		self.writer.close().await.map_err(said)
	}

	/// Abort the stream with `reason`.
	pub fn abort(self, reason: Js<Item>) {
		self.writer.abort(Some(reason.as_ref()));
	}
}

/// Lock `stream` to a reader and fail: the reader a second lock refuses.
pub fn lock_twice(stream: Js<ReadableStream>) -> String {
	let _first = ByteReader::new(&stream);
	match ByteReader::new(&stream) {
		Ok(_) => "locked twice".to_string(),
		Err(error) => said(error),
	}
}
