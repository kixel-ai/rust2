//! `Copy` aggregates copied and then overwritten, which the original must not see, apart
//! from `lang`'s other writes into the same type. Each feature makes that write another
//! kind.
//!
//! `harness::run` is the entry point both sides of the differential test run.

pub mod harness;
#[cfg(target_arch = "wasm32")]
#[path = "../../wasm.rs"]
mod wasm;
#[cfg(target_arch = "wasm32")]
use harness::run as entry;
