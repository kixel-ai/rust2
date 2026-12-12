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
