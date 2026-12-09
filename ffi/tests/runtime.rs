//! Consolidated runtime, ABI, and loom integration tests for `rust2-ffi`.
//!
//! Kept in one crate so Cargo compiles and links them once instead of ten separate `opt-level = 3`
//! binaries, while `fixtures.rs` remains its own target for `--test fixtures` recipes.

#![allow(
	clippy::duplicate_mod,
	clippy::module_inception,
	reason = "each loom model mounts runtime/std and loom helpers in its own module scope"
)]

mod abi;
mod borrow;
mod future;
mod hold;
mod lend;
mod lender;
mod owner;
mod reclaim;
mod refs;
mod thread;
