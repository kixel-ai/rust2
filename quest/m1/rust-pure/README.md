# rust-pure: MIR purity and no-panic verification

## Goal

Build `rust-pure` (`nightly/driver/pure/`, crate/binary `rust2-pure`, flake app `github:kixel-ai/rust2#pure`, `cfg(rust_pure)`), a zero-config `rustc_private` MIR reachability verifier that proves crates or functions are **pure** (no reachable OS syscalls, clocks/timers, I/O, threads, or OS RNG) and/or **panic-free** (no reachable panic paths), giving `moq`, `moq.pro`, and `rind` compile-time guarantees with full call-chain source spans instead of relying solely on fuzzing or runtime sandboxes.

Non-goals: replacing `rust2-lite` (which stays the compile-CPU linter), proving functional mathematical correctness (which stays with Lean 4 in `rind` and model checking in `klaw`), or silently ignoring opaque `extern`/inline-asm calls.

## Plan

- Separate from [rust2-lite](/nightly/driver/lite/README.md) so compile-CPU linting (`rust_lite::*`) and MIR purity/no-panic verification (`rust_pure::*`) keep clean responsibilities and CLI contracts.
- Reuse `rust2-driver`'s host-target MIR sysroot (`nightly/driver/launch/`) and the whole-program MIR reachability walker pattern already proven in `nightly/extract/src/wasm.rs` so std/core/alloc bodies are inspected transparently rather than treated as black boxes.
- Ship [pure-crates](/quest/m1/rust-pure/pure-crates.md) first as the core driver + purity verifier (subsuming determinism, zero-shim `mir-vm` compatibility, WASM safety, and sandboxing in one check), then layer [no-panic](/quest/m1/rust-pure/no-panic.md) (`--deny-panic` + optional LLVM-IR proof pass) over the same reachability engine.

## Related

- [rust2-lite](/nightly/driver/lite/README.md) - sibling compile-CPU linter (`rust_lite::*`)
- [mir-vm](/quest/m2/mir-vm/README.md) - pure crates proven by `rust-pure` run directly in `mir-vm` with zero OS shims
- [Unify rustc_private drivers and drop redundant nightly pin](/quest/m2/driver-unify.md) - shares `rust2-driver-launch` and `Invocation` plumbing across drivers
