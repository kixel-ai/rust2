# [S] Default rust2-pure to purity and panic checks with trap diagnostics

## Goal

Make `rust2-pure` enforce both purity and panic-freedom by default with automatic lazy LLVM `-O3` proof discharge (opt-out via `--allow-impure`, `--allow-panic`, `--no-llvm-proof`), and report every surviving panic trap per root classified by kind (`bounds`, `overflow`, `slice`, `div-by-zero`, `unwrap/expect`, `explicit-panic`, `alloc-capacity`, `other`) with source spans, so authors and agents can eliminate traps in safe Rust without `unsafe`.

Non-goals: adding granular host capability classes (`fs`/`net`/`clock`/`rng`/`env`/`proc`, dropped until a concrete crate needs partial-effect gating), changing Rust syntax, or embedding an SMT refinement solver.

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan`): ✅ default `rust2-pure` to purity + panic-freedom + lazy LLVM `-O3` discharge (opt-out flags) and report classified surviving traps per root (rejected: keeping `--deny-panic` opt-in; keeping `--llvm-proof` opt-in; dropping impure default; adding granular capability classes `fs`/`net`/`clock` now).

- **Opt-out CLI defaults (`nightly/driver/pure/src/lib.rs`, `roots.rs`):**
  - Default `rust2-pure` (without `--annotated-only`) to checking both `Effect::Impure` and `Effect::Panic`, with lazy LLVM `-O3` discharge enabled whenever MIR finds a panic witness on an eligible local root (zero LLVM cost when MIR already proves panic-free).
  - Replace the opt-in `--deny-impure`, `--deny-panic`, and `--llvm-proof` flags with opt-out `--allow-impure`, `--allow-panic`, and `--no-llvm-proof` (breaking CLI change in place per `AGENTS.md`), keeping `--deny-alloc`, `--deny-lock`, and `--annotated-only`.
  - Drop the now-redundant `no_panic(llvm)` attribute argument (`crate::roots::llvm` in `nightly/driver/pure/src/verify.rs:232`): `--annotated-only` inherits the default lazy LLVM `-O3` discharge and accepts `--no-llvm-proof` alongside it, while rejecting contradictory root-selection combinations (`--annotated-only` paired with `--allow-impure`, `--allow-panic`, `--deny-alloc`, or `--deny-lock`, or both `--allow-impure` and `--allow-panic` with neither `--deny-alloc` nor `--deny-lock`).
- **Classified surviving-trap diagnostics (`nightly/driver/pure/src/verify.rs`, `proof.rs`):**
  - Collect every distinct reachable panic/trap site per failing root rather than stopping at one BFS witness, classifying each trap from MIR/lang-item/path metadata (`bounds`, `overflow`, `slice`, `div-by-zero`, `unwrap/expect`, `explicit-panic`, `alloc-capacity`, `other`).
  - When lazy LLVM proof runs and cannot prove a root panic-free, distinguish traps surviving in optimized LLVM IR from MIR-only or opaque/deferred witnesses and emit a compact per-root summary (e.g. `3 surviving traps: 2 bounds, 1 overflow`) followed by each trap's source span and call chain.
- **Docs & verification:**
  - Update [nightly/driver/pure/README.md](/nightly/driver/pure/README.md) and [nightly/driver/pure/tests/check.rs](/nightly/driver/pure/tests/check.rs) for the opt-out defaults, lazy LLVM proof discharge, and classified multi-trap diagnostics (covering bounds, overflow, slice, div-by-zero, and explicit panic traps plus LLVM-discharged vs surviving cases).

## Related

- [rust2-pure](/nightly/driver/pure/README.md) - driver documentation and prior `moq-net`/`kuic`/`rind` decoder pilot
