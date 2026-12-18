//! Browser `WebTransport`: a session over HTTP/3 to a server, its streams, and its datagrams.
//!
//! [`Session::connect`] opens a session, which is shared by reference: accepting, opening,
//! receiving a datagram, and waiting for it to close each take `&self` and a
//! [`kio::Waiter`], any number at once, and keep what a poll that is abandoned was waiting
//! for, such as a stream the peer opened, for the next poll. Each stream is owned: a
//! [`SendStream`] and a [`RecvStream`] are polled with a [`Context`], as
//! [`rust2_web_streams`]' writers and readers are.
//!
//! What a browser carries is narrower than the protocol in places, so the types are too: a
//! stream's reset and stop codes are a byte, as both Chromium and Firefox carry them, and a
//! browser that lacks a feature, such as `getStats` or `sendOrder`, refuses it with
//! [`Error::Unsupported`] rather than ignoring it.
//!
//! [`Context`]: std::task::Context

mod error;
mod host;
mod session;
mod stats;
mod stream;

#[cfg(test)]
mod test;

pub use error::Error;
pub use rust2_web_streams::Reason;
pub use session::{Connecting, DATAGRAM_BUFFER, Session};
pub use stats::Stats;
pub use stream::{RecvStream, SendStream};

/// How [`Session::connect`] connects, as `WebTransportOptions` says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Options {
	/// The SHA-256 hashes of the certificates to accept from the server instead of verifying
	/// it with the browser's trust store, as `serverCertificateHashes` takes them. The
	/// browser accepts such a certificate only if it is valid for at most 14 days and its
	/// key is ECDSA, and Firefox refuses them with [`Self::allow_pooling`].
	pub server_certificate_hashes: Vec<[u8; 32]>,
	/// Whether the session may share its connection with others, as `allowPooling` says.
	pub allow_pooling: bool,
	/// Whether the session fails rather than fall back to a transport without datagrams, as
	/// `requireUnreliable` says.
	pub require_unreliable: bool,
	/// What the browser's congestion control should favor.
	pub congestion_control: CongestionControl,
	/// The application protocols offered, most preferred first, of which the server picks
	/// one: [`Session::protocol`].
	pub protocols: Vec<String>,
}

/// What a session's congestion control favors, as `WebTransportCongestionControl` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CongestionControl {
	/// The browser's choice.
	#[default]
	Default,
	/// Throughput.
	Throughput,
	/// Low latency.
	LowLatency,
}
