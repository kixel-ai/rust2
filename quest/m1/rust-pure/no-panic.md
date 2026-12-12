# [M] Add --deny-panic and rust_pure::no_panic to rust-pure

## Goal

Extend `rust2-pure` with `--deny-panic` (crate-wide) and item-level `#[cfg_attr(rust_pure, rust_pure::no_panic)]` to prove at compile time that selected parsers and protocol cores (`moq-net`, `kuic`, `moq-mux`, `hang`, and `rind` DER/ASN.1/key/signature parsers) cannot reach any panic path, reporting full call-chain source spans when a panic is reachable, with an optional `--llvm-proof` pass for release-proven bounds-checked slices.

Non-goals: replacing Lean 4 cryptographic math proofs in `rind`, replacing protocol fuzzing for logic bugs, or silently trusting unverified `unsafe` / `extern` boundaries.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Implement `--deny-panic` / `rust_pure::no_panic` in `rust-pure` using post-opt MIR reachability first (refusing any reachable `core::panicking::*` / formatting / overflow / bounds-check panic path with full call-chain spans) plus an optional `--llvm-proof` pass inspecting optimized release LLVM IR for functions whose bounds checks LLVM proves away (rejected: MIR-only without LLVM-IR fallback; LLVM-IR-only with poor spans and slow debug iteration).

Implementation:
- **MIR no-panic reachability pass (`nightly/driver/pure/`):**
  - Run after MIR optimizations (`optimized_mir`) over `rust2-pure`'s MIR sysroot reachability walker.
  - Refuse any reachable call or `Assert` terminator leading to `core::panicking::*`, `std::panicking::*`, `core::slice::index::slice_*_index_fail`, arithmetic overflow/divide-by-zero checks, `Option::unwrap` / `Result::expect`, `unreachable!`, `todo!`, or `alloc::raw_vec::capacity_overflow` (keep OOM abort handling configurable only if explicitly opted out via `--allow-oom`, defaulting to strict refusal or clearly documenting the OOM boundary so unchecked `Vec::reserve` vs fallible `try_reserve` is unambiguous).
  - Print the full MIR call chain from the checked root (`#[cfg_attr(rust_pure, rust_pure::no_panic)]` item or public root under `--deny-panic`) down to the exact `Assert` or panic site with `file:line:col` spans.
  - Support `#[cfg_attr(rust_pure, allow(rust_pure::panic, reason = "..."))]` for audited boundaries (such as unreachable invariants proven externally).
- **Optional `--llvm-proof` pass for LLVM-proven bounds elimination:**
  - Some idiomatic slice parsers rely on LLVM value-range propagation (e.g., `if buf.len() >= 4 { buf[..4] }`) that MIR optimizations alone do not eliminate.
  - When `--llvm-proof` is enabled (or on items annotated `#[cfg_attr(rust_pure, rust_pure::no_panic(llvm))]`), compile the target with release LLVM optimizations (`-C opt-level=3`, `panic=abort`) and inspect the emitted LLVM IR / object symbol table for any surviving reference to panic symbols (`core::panicking::*`, `rust_begin_unwind`, slice/bounds failure symbols).
  - If a panic symbol survives LLVM optimization, map back to the MIR call-chain span and fail with a compile error; never fall back to a warning or linker-error hack without a span.
- **Verification and dogfooding:**
  - Fixtures proving: fallible slice/varint parsers using `.get()`/`checked_*`/`split_at_checked` pass in MIR mode; indexing/overflow/unwrap fail with exact spans; `if buf.len() >= 4 { buf[0..4] }` fails strict MIR mode with a clear hint and passes under `--llvm-proof`; `#[cfg_attr(rust_pure, allow(rust_pure::panic, reason = "..."))]` works as expected.
  - Dogfood on `moq-net` / `kuic` wire decoders and `rind` DER/ASN.1/key parsers (complementing `rind`'s `rustls-provider-panics` and `fuzz-every-primitive` checks), recording every real panic path uncovered.

## Required

- [Build rust-pure driver and pure-crate MIR reachability check](/quest/m1/rust-pure/pure-crates.md) - provides the `rust2-pure` driver, MIR sysroot plumbing, and reachability walker
