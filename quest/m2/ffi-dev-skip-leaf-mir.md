# [S] Measure and cache leaf-body MIR extraction in rust2-ffi

## Goal

Measure the exact CPU and wall time spent inside `nightly/extract/src/leaf.rs`, `collect.rs`, and `wasm.rs` during `rust2-ffi` extraction on `moq` and `ffi/fixtures/api`, and — if measurements show material cost — content-hash-cache leaf-MIR reachability results per crate/body digest so unchanged crates/bodies do not re-walk MIR on edit-to-export iterations while preserving every compile-time refusal and byte-for-byte identical IR.

Non-goals: weakening or skipping `Leaves` compile-time refusals (which back `rust2-ffi`'s span-checked refusals), duplicating `ffi/src/cli.rs:205-210`'s existing gating of `wasm.rs` to web exports, adding a config file, or changing `rust2-ir`'s schema.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`, tightened in PR review): ✅ measure `leaf.rs` / `collect.rs` / `wasm.rs` MIR extraction cost on `moq` first, then cache unchanged leaf-MIR walks by body/crate digest only if the measured share justifies it (or close with evidence if negligible).

Implementation:
- **Measure first:**
  - Instrument `nightly/extract/src/driver.rs`, `collect.rs`, `leaf.rs`, and `wasm.rs` on `moq` (and `ffi/fixtures/api`) to break down time spent in `rustc` analysis vs HIR/type collection vs `leaf.rs` / `wasm.rs` whole-program MIR reachability (noting `ffi/src/cli.rs:205-210` already skips `wasm.rs` when no web binding is emitted).
  - Record numbers in [bench/ffi/README.md](/bench/ffi/README.md).
- **Cache unchanged leaf-MIR walks (only if measured cost is material):**
  - Key cached `leaf.rs` / `wasm.rs` reachability results by reachable crate/body content digest and target/feature set so incremental edit-to-export iterations reuse unchanged leaf results without dropping any compile-time refusal.
  - Verify byte-for-byte identical IR, refusals, and generated bindings against an uncached run.
