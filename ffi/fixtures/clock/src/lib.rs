//! Timers on kio's ambient clock, as moq-net's `Server::accept` arms its deadline: natively a
//! Tokio reactor's, and in the web module a clock of its own, which JavaScript's timer moves.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

/// What the caller finishes, as a client's handshake.
pub type Handshake = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Wait `duration`.
pub async fn sleep(duration: Duration) {
	kio::clock::sleep(duration).await;
}

/// Whether `handshake` finished within `timeout` of the accept's first poll, which arms its
/// deadline, as moq-net's `Server::accept` does.
pub async fn accept(timeout: Duration, handshake: Handshake) -> bool {
	kio::clock::timeout(timeout, handshake).await.is_ok()
}

/// [`accept`], with its deadline armed as the accept is made, before any poll.
pub fn accept_armed(timeout: Duration, handshake: Handshake) -> impl Future<Output = bool> + Send {
	let accept = kio::clock::timeout(timeout, handshake);
	async move { accept.await.is_ok() }
}

/// Arm a timer `duration` from now whose waker panics once it fires, as a faulty executor's
/// might, so the deadline's wake panics.
pub fn arm_panicking(duration: Duration) {
	struct Panics;
	impl std::task::Wake for Panics {
		fn wake(self: std::sync::Arc<Self>) {
			panic!("the deadline's waker panicked");
		}
	}
	let waker = std::task::Waker::from(std::sync::Arc::new(Panics));
	let mut sleep = Box::pin(kio::clock::sleep(duration));
	let mut cx = std::task::Context::from_waker(&waker);
	assert!(sleep.as_mut().poll(&mut cx).is_pending());
	// Kept armed: dropping it would disarm its deadline.
	std::mem::forget(sleep);
}

/// A deadline queue of the caller's own, which only `enter` makes the ambient clock.
pub struct Queue(kio::clock::Deadlines);

/// [`Queue::enter`]'s queue, the ambient clock until this drops, across calls.
pub struct Entered(#[expect(dead_code, reason = "held for its drop")] kio::clock::Entered);

impl Queue {
	/// A queue at the ambient clock's instant.
	#[expect(clippy::new_without_default, reason = "it reads the clock")]
	pub fn new() -> Self {
		Self(kio::clock::Deadlines::new(kio::clock::now()))
	}

	/// Make the queue the ambient clock until the guard drops, as moq's `clock::Deadlines` does.
	pub fn enter(&self) -> Entered {
		Entered(self.0.enter())
	}

	/// Whether a deadline is armed on the queue.
	pub fn armed(&self) -> bool {
		self.0.next().is_some()
	}
}
