//! Browser `ReadableStream` and `WritableStream` readers and writers for crates a rust2-wasm
//! web module runs, over [`rust2_web_host`]'s typed JavaScript objects and promises.
//!
//! Each reads or writes through a poll function, as [`ByteReader::poll_read`] and
//! [`Writer::poll_write`], with an `async` method beside it. A poll takes a [`Context`], which a
//! `kio::Waiter`'s `context()` gives. A read or a wait for `ready` in flight outlives a poll
//! that is abandoned, as by a `select!` or a timeout, so no chunk is lost: the next poll
//! takes it. Dropping a reader cancels its stream, and dropping a writer closes its, each
//! releasing the stream's lock.
//!
//! Off the web no stream exists, so the crate builds for every target, and a native build
//! never holds one.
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

mod error;
mod host;
mod reader;
mod uint8;
mod writer;

#[cfg(test)]
mod test;

pub use error::{Error, Reason};
pub use reader::{ByteReader, Chunk, Reader};
pub use writer::Writer;
