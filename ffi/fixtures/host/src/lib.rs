//! JavaScript objects and promises a crate holds through rust2-web-host, which the web
//! binding passes and returns by token: each checked against its class as it crosses in,
//! released or closed as Rust drops it, and a promise awaited as a cancel-safe future on the
//! module's own clock.

use std::sync::Mutex;
use std::time::Duration;

use rust2_web_host::{Js, JsPromise, Promise, ReadableStream, WritableStream};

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

/// Frames JavaScript gave Rust, kept until it drops.
#[derive(Default)]
pub struct Frames {
	kept: Vec<Js<Frame>>,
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

	/// Whether `promise` fulfilled, once it settles, borrowing these until then.
	pub async fn wait(&self, promise: Js<Promise>) -> bool {
		JsPromise::new(promise).await.is_ok()
	}
}
