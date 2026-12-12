//! Compresses and inflates through flate2's `Compress` and `Decompress` with its zlib-rs
//! backend, which translation runs as zlib-rs's WASM module, so this config binds nothing.
//! `calls` logs every call's status or error, what it consumed and wrote, and the totals;
//! `frames` is moq-net's per-frame DEFLATE framing, whose compressed bytes it logs.
//!
//! `harness::run` is the entry point both sides of the differential test run.

mod calls;
mod frames;
pub mod harness;
#[cfg(target_arch = "wasm32")]
#[path = "../../wasm.rs"]
mod wasm;
#[cfg(target_arch = "wasm32")]
use harness::run as entry;
