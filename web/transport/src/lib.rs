//! Browser `WebTransport`, `WebSocket`, and `fetch` for crates a rust2-wasm web module runs,
//! over [`rust2_web_host`]'s typed JavaScript objects and promises and [`rust2_web_streams`]'
//! readers and writers, with no wasm-bindgen.
//!
//! - [`web_transport`] connects a [`web_transport::Session`], shared by reference: each of
//!   its waits takes `&self` and a [`kio::Waiter`], so any number of tasks accept, open, and
//!   receive at once. Its streams are owned, polled with a [`Context`] as
//!   [`rust2_web_streams`]' are.
//! - [`web_socket`] connects a [`web_socket::WebSocket`] that sends and receives whole
//!   messages, waiting while the browser buffers more than a threshold.
//! - [`fetch`] sends an [`http::Request`] and reads its whole [`http::Response`], aborting
//!   the request once its future drops.
//!
//! Each wait is a poll function first, with an `async` method beside it, and is cancel-safe:
//! a poll that is abandoned, as by a `select!` or a timeout, loses no stream, chunk,
//! datagram, or message, which the next poll takes. Dropping a session, socket, or request
//! closes or aborts it, as does unloading the module.
//!
//! The runtime implements them as the host modules `rust2-web/webtransport@1`,
//! `rust2-web/websocket@1`, and `rust2-web/fetch@1` of
//! [`host.ts`](../../ffi/wasm/runtime/host.ts). Off the web none exists, so the crate builds
//! for every target, and a native build never holds one.
//!
//! [`Context`]: std::task::Context

#![cfg_attr(
	not(test),
	deny(
		clippy::unwrap_used,
		clippy::expect_used,
		clippy::panic,
		clippy::indexing_slicing,
		clippy::arithmetic_side_effects,
		clippy::await_holding_lock
	)
)]

pub mod fetch;
mod js;
pub mod web_socket;
pub mod web_transport;

#[cfg(test)]
mod test;
