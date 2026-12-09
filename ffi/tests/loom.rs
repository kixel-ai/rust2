//! Consolidated loom model-checking integration tests for `rust2-ffi`.
//!
//! Kept in its own crate separate from `tests/runtime.rs` and `tests/fixtures.rs` so Cargo
//! compiles and links all six models once instead of six separate `opt-level = 3` binaries
//! without letting edits to non-loom tests (`abi`, `owner`, `refs`, `lender`, `runtime/std/lib.rs`)
//! change this executable's bytes and invalidate `loom/verdict.rs` stamps.

#![allow(
	clippy::duplicate_mod,
	clippy::module_inception,
	reason = "each loom model mounts runtime/std and loom helpers in its own module scope"
)]

mod borrow;
mod future;
mod hold;
mod lend;
mod reclaim;
mod thread;
