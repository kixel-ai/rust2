# [M] Build rust-pure driver and pure-crate MIR reachability check

## Goal

Build `rust2-pure` (`nightly/driver/pure/`, flake app `github:kixel-ai/rust2#pure`) to verify that selected crates or functions are **pure**: walking reachable MIR across the crate, its dependencies, and `std` via `rust2-driver`'s MIR sysroot, deciding purity by leaf foreign `extern` imports and `asm!` (following `nightly/extract/src/wasm.rs`'s import-driven design rather than a brittle `std` path list) so any reachable OS syscall, I/O, clock/timer, OS RNG (including `HashMap::new` / `RandomState`), filesystem, network, environment, thread spawn, or unallowed `extern` / `asm!` call is refused with a full call-chain source span.

Non-goals: maintaining a hand-curated denylist of `std::sys::*` paths (which goes stale on nightly bumps and is redundant with leaf `extern`/import reachability), allowing `HashMap::new` / `RandomState` by default in pure mode, claiming bit-exact determinism over raw heap addresses, or running without source spans.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`, tightened in PR review):
- ✅ Name the purity and no-panic verifier `rust-pure` (`nightly/driver/pure/`, crate/binary `rust2-pure`, `cfg(rust_pure)`, `rust_pure::pure` / `rust_pure::impure`) rather than overloading `rust2-lite` (which stays the compile-CPU linter).
- ✅ Focus on **pure crates** decided by leaf foreign `extern` imports and `asm!` (refusing all reachable OS syscalls, clocks/timers, OS RNG including `HashMap`/`RandomState`, fs, net, env, threads, and unallowed `extern`/`asm!`, while allowing pure computation, heap allocation via `alloc`, pure `core::arch` SIMD intrinsics, and explicitly annotated pure crypto `naked_asm!` / `asm!` boundaries for `rind`), supporting both crate-wide checking (`rust2-pure -- -p <crate>`) and item-level opt-in (`#[cfg_attr(rust_pure, rust_pure::pure)]`) plus scoped escape hatches (`#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "..."))]`) (rejected: a fragile `std` path denylist; exempting `HashMap`/`RandomState`; crate-wide only without item-level attributes).

- ✅ [Stop purity at the panic runtime](https://github.com/kixel-ai/rust2/pull/1744#issuecomment-7675412914). Check argument evaluation and explicit I/O before panic. Exclude panic handling (the `panic_fmt` handoff to `panic_impl`, the standard handler and user hooks), so `Vec::with_capacity` passes even when capacity overflow is possible. Rejecting panic paths belongs to [no-panic](/quest/m1/rust-pure/no-panic.md).

- ✅ [Report calls that depend on the caller's type as obligations](https://github.com/kixel-ai/rust2/pull/1744#issuecomment-7676911521). Check public generic roots and every resolvable call through generic helpers. Report a conditional pass with a span for each unresolved trait call such as `R::chunk` (“pure if `R: Buf` is pure”). Check the selected impl at concrete call sites. Test the conditional pass and refusals for foreign I/O in both a generic helper and a concrete impl. Rejected refusing all generic roots or silently skipping them.

- ✅ [Refuse unresolved function-pointer calls with a span](https://github.com/kixel-ai/rust2/pull/1744#issuecomment-7679549370). Keep obligations limited to type parameters. Test borrowed reads and proven-pure targets passing, and an unresolved callback in a concrete value failing, including the drop of an owned `Bytes` on an error path. Rejected caller obligations on values.

Implementation:
- **Driver and CLI (`nightly/driver/pure/`):**
  - Mirror `nightly/driver/lite/`'s Cargo-wrapper UX (`just driver pure -- -p <pkg>`, `nix run github:kixel-ai/rust2#pure`), building workspace dependencies against `rust2-driver`'s MIR sysroot (`-Zalways-encode-mir`) in `target/rust2-pure` so `std`/`core`/`alloc` and dependency bodies are inspectable.
  - Set `--cfg rust_pure` so crates can declare `check-cfg = ["cfg(rust_pure)"]` in `[lints.rust]` and keep stable `cargo check` warning-free.
  - Support crate-wide purity mode (`--deny-impure`, enabled by default when no narrower check flag is selected) checking all public roots (or binary `main`) of selected workspace crates, plus `--annotated-only` (require at least one annotated root across the selection) for item-level `#[cfg_attr(rust_pure, rust_pure::pure)]` on functions/modules/impls in otherwise impure crates.
- **Import-driven MIR reachability purity walker:**
  - Build on the shared `rust2-driver-launch` / MIR sysroot plumbing and shared parameterized whole-program monomorphized MIR reachability walker (`mir_body` + trait/`dyn`/closure/vtable/drop-glue/static expansion; handle dynamic dispatch conservatively by collecting concrete impls in scope or refusing unresolvable foreign trait objects with a span) rather than duplicating driver setup or `nightly/driver/src/reach.rs`'s traversal.
  - Classify leaf boundaries strictly by foreign `extern` imports / intrinsics / `asm!` (as `nightly/extract/src/wasm.rs:12-13` does: *"the imports, not a list of std's paths, decide"*):
    - **Allowed leaves:** pure Rust/MIR computation, `core` intrinsics (arithmetic, bit ops, slice/ptr ops, `core::arch` pure SIMD/crypto intrinsics), Rust allocator symbols (`__rust_alloc`, `__rust_alloc_zeroed`, `__rust_realloc`, `__rust_dealloc`, `__rust_alloc_error_handler`), and pure libm math functions (no FP-env mutation).
    - **Refused with call-chain span:** every other reachable `extern` / C / libc / OS import (which automatically catches `fs`, `net`, `io`, `env`, `process`, `thread`, `Instant::now`, `SystemTime::now`, `thread::sleep`, and `getrandom` / `HashMap::new` / `RandomState` without maintaining any `std::sys` path list), and any inline `asm!` or `naked_asm!` unless explicitly audited and annotated with `#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "..."))]` (which lets `rind`'s audited pure crypto `naked_asm!` functions pass cleanly with an explicit reason at each asm boundary).
  - Respect `#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "..."))]` at the annotated function boundary (stopping traversal there and recording the reason in verbose output).
  - Emit concise, agent-first diagnostics: failing root item, full MIR call chain with `file:line:col` spans down to the refused `extern` import or `asm!`, and exit non-zero on any violation.
- **Verification and dogfooding:**
  - Unit and fixture tests covering: pure compute + `Vec`/`BTreeMap`/`Bytes` (passes), `HashMap::new()` / `RandomState` (refused with call chain to OS RNG import), `Instant::now()` / `SystemTime::now()` / `std::fs::read` / `std::env::var` / `std::thread::spawn` / `extern "C"` / inline `asm!` / `naked_asm!` (all refused with call-chain spans), `BTreeMap` / seeded `HashMap::with_hasher` (passes), item-level `rust_pure::pure` in a mixed crate, and `allow(rust_pure::impure, reason = "...")` escape hatch (including audited `naked_asm!` crypto).
  - Dogfood against `moq-net --no-default-features` and pure `rind` primitive modules, recording findings and verifying pure crates pass with zero false positives.

## Waiting

- Maintainer: Does re-exporting a dependency type make its public associated functions independent purity roots? Even without default features, `moq_net::clock::Instant` re-exports a type whose `now()` reads the ambient clock. A crate that only re-exports `std::time::Instant` and never reads time distinguishes the choices.
  - Include public methods on re-exported types (Recommended) - A downstream caller can read the clock through the checked crate's public API. This matches the facade traversal in rust2-extract.
  - Check dependency methods only when called - A type re-export alone would pass. A checked function calling `Instant::now()` would still fail.
