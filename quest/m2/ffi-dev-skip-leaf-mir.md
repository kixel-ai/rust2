# [S] Skip or cache leaf-body MIR extraction in rust2-ffi dev iterations

## Goal

Measure the exact CPU and wall time spent inside `nightly/extract/src/leaf.rs` and `nightly/extract/src/wasm.rs` during `rust2-ffi` extraction on `moq`, and skip or content-hash-cache leaf-body MIR reachability walks during fast dev/check iterations whenever only public signatures changed or leaf bodies are unchanged, cutting `rust2-ffi` edit-to-export latency without changing generated ABI or refusing fewer invalid constructs in full exports.

Non-goals: weakening compile-time refusals in release or full exports, adding a config file, or changing `rust2-ir`'s schema.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ measure `leaf.rs` / `wasm.rs` MIR extraction cost on `moq` and cut redundant leaf-body MIR walks on dev iterations.

Implementation:
- **Measure first:**
  - Instrument `nightly/extract/src/driver.rs`, `leaf.rs`, and `wasm.rs` on `moq` (and `ffi/fixtures/api`) to break down time spent in `rustc` analysis vs `collect.rs` (HIR/type collection) vs `leaf.rs` / `wasm.rs` (whole-program MIR reachability over the MIR sysroot).
  - Record numbers in [bench/ffi/README.md](/bench/ffi/README.md).
- **Cut redundant leaf-body MIR walks:**
  - Only run the WASM/leaf MIR reachability walk (`wasm.rs` / `leaf.rs`) when a selected target requires it (e.g., skipping WASM-specific MIR reachability when exporting non-WASM native targets only, and keying cached leaf-MIR results by reachable crate/body digest when the target set does require it).
  - Preserve every compile-time refusal with source spans on full exports and target-matched exports; verify byte-for-byte identical IR and generated bindings against an uncached run.
