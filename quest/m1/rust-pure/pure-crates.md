# [M] Build rust-pure driver and pure-crate MIR reachability check

## Goal

Build `rust2-pure` (`nightly/driver/pure/`, flake app `github:kixel-ai/rust2#pure`) to verify that selected crates or functions are **pure**: walking reachable MIR across the crate, its dependencies, and `std` via `rust2-driver`'s MIR sysroot, refusing any reachable OS syscall, `std::sys` I/O, clock/timer, OS RNG (including `HashMap::new` / `RandomState`), filesystem, network, environment, thread spawn, or non-allowlisted `extern` / `asm!` call with a full call-chain source span.

Non-goals: building a hand-curated denylist of nondeterministic `std` functions separate from syscall/OS reachability, allowing `HashMap::new` / `RandomState` by default in pure mode, or running without source spans.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Name the purity and no-panic verifier `rust-pure` (`nightly/driver/pure/`, crate/binary `rust2-pure`, `cfg(rust_pure)`, `rust_pure::pure` / `rust_pure::impure`) rather than overloading `rust2-lite` (which stays the compile-CPU linter).
- ✅ Focus on **pure crates** (refusing all reachable OS syscalls / `std::sys` I/O, clocks/timers, OS RNG including `HashMap`/`RandomState`, fs, net, env, threads, and raw `extern`/`asm!`, while allowing pure computation, heap allocation via `alloc`, and pure `core::arch` SIMD intrinsics), supporting both crate-wide checking (`rust2-pure -- -p <crate>`) and item-level opt-in (`#[cfg_attr(rust_pure, rust_pure::pure)]`) plus scoped escape hatches (`#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "..."))]`) (rejected: a fragile nondeterminism-only denylist; exempting `HashMap`/`RandomState`; crate-wide only without item-level attributes).

Implementation:
- **Driver and CLI (`nightly/driver/pure/`):**
  - Mirror `nightly/driver/lite/`'s Cargo-wrapper UX (`just driver pure -- -p <pkg>`, `nix run github:kixel-ai/rust2#pure`), building workspace dependencies against `rust2-driver`'s MIR sysroot (`-Zalways-encode-mir`) in `target/rust2-pure` so `std`/`core`/`alloc` and dependency bodies are inspectable.
  - Set `--cfg rust_pure` so crates can declare `check-cfg = ["cfg(rust_pure)"]` in `[lints.rust]` and keep stable `cargo check` warning-free.
  - Support crate-wide purity mode (`--deny-impure`, enabled by default when no narrower check flag is selected) checking all public roots (or binary `main`) of selected workspace crates, plus item-level `#[cfg_attr(rust_pure, rust_pure::pure)]` on functions/modules/impls in otherwise impure crates.
- **MIR reachability purity walker:**
  - Reuse the whole-program monomorphized MIR reachability traversal pattern from `nightly/extract/src/wasm.rs` (`mir_body` + trait/closure/vtable/drop-glue expansion; handle dynamic dispatch conservatively by collecting every concrete impl in scope or refusing unresolvable foreign trait objects with a span).
  - Classify leaf boundaries soundly:
    - **Allowed:** pure Rust/MIR computation, `core` intrinsics (arithmetic, bit ops, slice/ptr ops), heap allocation (`alloc::alloc::*` / `__rust_alloc` / `__rust_realloc` / `__rust_dealloc`), pure math libm intrinsics (`sqrt`, `sin`, etc. without FP env mutation), and explicitly allowlisted pure `core::arch` SIMD / crypto instructions (AES-NI, SHA, NEON, AVX2, etc.).
    - **Refused with call-chain span:** any reachable `extern` FFI / `libc` call, `std::sys::*` OS PAL call (fs, net, io, process, env, thread, pal time/clock, `Instant::now`, `SystemTime::now`, `thread::sleep`, `std::sys::random` — which catches `HashMap::new` / `RandomState` automatically), global mutable OS/process state (`env::var`, `args`, `current_dir`), and any inline `asm!` outside the pure-instruction allowlist.
  - Respect `#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "..."))]` at the annotated function boundary (stopping traversal there and recording the reason in verbose output).
  - Emit concise, agent-first diagnostics: failing root item, full MIR call chain with `file:line:col` spans down to the impure leaf, and exit non-zero on any violation.
- **Verification and dogfooding:**
  - Unit and fixture tests covering: pure compute + `Vec`/`BTreeMap`/`Bytes` (passes), `HashMap::new()` / `RandomState` (refused with call chain to `std::sys::random`), `Instant::now()` / `SystemTime::now()` / `std::fs::read` / `std::env::var` / `std::thread::spawn` / `extern "C"` / inline `asm!` (all refused with call-chain spans), `BTreeMap` / seeded `HashMap::with_hasher` (passes), item-level `rust_pure::pure` in a mixed crate, and `allow(rust_pure::impure, reason = "...")` escape hatch.
  - Dogfood against `moq-net --no-default-features` and pure `rind` primitive modules, recording findings and verifying pure crates pass with zero false positives.
