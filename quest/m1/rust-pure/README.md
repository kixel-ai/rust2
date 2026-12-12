# rust-pure: MIR purity and no-panic verification

## Goal

Build `rust-pure` (`nightly/driver/pure/`, crate/binary `rust2-pure`, flake app `github:kixel-ai/rust2#pure`, `cfg(rust_pure)`), a zero-config `rustc_private` MIR reachability verifier that proves crates or functions are **pure** (no reachable OS syscalls, clocks/timers, I/O, threads, or OS RNG via foreign `extern` imports or unallowed `asm!`) and/or **panic-free** (no reachable panic paths), giving `moq`, `moq.pro`, and `rind` compile-time guarantees with full call-chain source spans instead of relying solely on fuzzing or runtime sandboxes.

Non-goals: replacing `rust2-lite` (which stays the compile-CPU linter), guaranteeing bit-exact cross-run determinism across heap pointer addresses or target-specific SIMD portability (`mir-vm` and `rust2-wasm` keep their own independent reachable-MIR target validation), proving functional mathematical correctness (which stays with Lean 4 in `rind` and model checking in `klaw`), or silently ignoring opaque `extern`/inline-asm calls.

## Plan

- Separate from [rust2-lite](/nightly/driver/lite/README.md) so compile-CPU linting (`rust_lite::*`) and MIR purity/no-panic verification (`rust_pure::*`) keep clean responsibilities and CLI contracts.
- Reuse `rust2-driver`'s host-target MIR sysroot (`nightly/driver/launch/`) and the import-driven whole-program MIR reachability walker pattern proven in `nightly/extract/src/wasm.rs` (sharing the extracted walker once [driver-unify](/quest/m2/driver-unify.md) lands) so `std`/`core`/`alloc` bodies are inspected transparently by their leaf foreign imports rather than a fragile `std::sys` path denylist.
- Ship [pure-crates](/quest/m1/rust-pure/pure-crates.md) first as the core driver + purity verifier (eliminating OS I/O, clocks/timers, and OS RNG/random-seeded `HashMap` at compile time), then layer [no-panic](/quest/m1/rust-pure/no-panic.md) (`--deny-panic` + optional LLVM-IR proof pass) over the same reachability engine.

## Related

- [rust2-lite](/nightly/driver/lite/README.md) - sibling compile-CPU linter (`rust_lite::*`)
- [mir-vm](/quest/m2/mir-vm/README.md) - pure crates proven by `rust-pure` avoid OS syscalls/clocks/RNG (while `mir-vm` retains its own independent reachable-MIR validation)
- [Unify rustc_private driver plumbing and shared MIR reachability walker](/quest/m2/driver-unify.md) - shares `rust2-driver-launch` and the parameterized MIR reachability walker across drivers
