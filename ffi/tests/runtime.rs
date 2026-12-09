//! Consolidated non-loom runtime and ABI integration tests for `rust2-ffi`.
//!
//! Kept in one crate so Cargo compiles and links them once instead of four separate `opt-level = 3`
//! binaries, while keeping the verdict-cached loom models in `tests/loom.rs` so edits here never
//! invalidate loom verdicts and `fixtures.rs` remains its own target for `--test fixtures` recipes.

#![allow(
	clippy::duplicate_mod,
	reason = "each test mounts runtime/std/lib.rs in its own module scope"
)]

mod abi;
mod lender;
mod owner;
mod refs;
