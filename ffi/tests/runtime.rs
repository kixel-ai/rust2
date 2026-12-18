//! Consolidated non-loom runtime and ABI integration tests for `rust2-ffi`.
//!
//! Kept in one crate so Cargo compiles and links them once instead of four separate
//! binaries, while keeping the verdict-cached loom models in `tests/loom.rs` so edits here never
//! invalidate loom verdicts and `fixtures.rs` remains its own target for `--test fixtures` recipes.

#![allow(
	clippy::duplicate_mod,
	reason = "each test mounts std/lib.rs in its own module scope"
)]

pub mod abi;
pub mod exit;
pub mod lender;
pub mod owner;
pub mod refs;
