# [L] Split JS/TS FFI backends into stable rust2-wasm and rust2-node over rust2-js

## Goal

Extract the shared TypeScript surface generator (`ffi/src/web.rs` shared TS logic, `ffi/src/js.rs`, `@rust2/std` helpers) into a stable `rust2-js` library crate, split Web WASM and Node-API into separate stable crates (`rust2-wasm`, `rust2-node`), require the post-generation Web host import check on both umbrella and standalone `rust2-wasm` CLI paths, and reduce `rust2-ffi` to a thin umbrella CLI orchestrating `rust2-extract`, backend-level `lock.rs`/`reuse.rs`, and the selected per-language crates once all other backend splits have landed.

Non-goals: merging `rust2-ts` with `rust2-wasm` (they remain separate binaries sharing `@rust2/std`), or changing the generated TypeScript API surface.

## Plan

Decided 2026-12-04 and amended 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ split into separate `rust2-wasm` and `rust2-node` crates over a small shared `rust2-js` library (React Native was cut in [delete-unused-ffi-targets](/quest/m0/delete-unused-ffi-targets.md); rejected: one combined `rust2-js` package).
Amended 2026-12-11 (maintainer, `/quest-plan` in `rust2`): ✅ place `ffi/js/`, `ffi/wasm/`, `ffi/node/`, and the thin `ffi/cli/` umbrella in the root stable workspace, port Web/Node packaging into Rust over `ffi/pack`, shrink `.github/workflows/bindings.yml` to a thin matrix caller over `rust2-pack`, and delete `ffi/release/package.py`, `test_package.py`, `central.sh`, and `consume-swift.sh`.

- `ffi/js` (`rust2-js`) owns shared TypeScript type/signature emission over `rust2-ir` and `@rust2/std`.
- `ffi/wasm` (`rust2-wasm`) owns Web/WASM binding + `wasm32-wasip1` glue generation (`ffi/runtime/rt.ts`, `ffi/runtime/web.rs` runtime glue, Web tests, and Rust npm/JSR packaging over `ffi/pack`). Give `nightly/extract` (`rust2-extract`) a post-generation Web host import checker entry point (wrapping `extract/src/wasm.rs`'s `rustc_driver` MIR walker, which takes the host's allowlist from rust2-ffi's `Backend` in process today, so unsupported imports like `std::fs::metadata` fail at their Rust span as in `ffi/fixtures/lacks`), passing the generated Web runtime's supported WASI import allowlist into `rust2-extract` on every check so mixed `rust2-extract`/`rust2-wasm` versions can never accept an import the emitted runtime lacks. Invoke that nightly helper unconditionally from both the umbrella `rust2-ffi` path and standalone `rust2-wasm` invocations, keeping `rust2-wasm` itself on stable Rust.
- `ffi/node` (`rust2-node`) owns Node-API glue + `rt.node.ts` + Node tests + Rust npm prebuild packaging over `ffi/pack` on stable Rust.
- Once `c-and-c-bindings`, `direct-bindings`, and this quest all land, turn `ffi/cli` (`rust2-ffi`) into a thin stable umbrella CLI (keeping `lock.rs` and `reuse.rs` above the generators and invoking `nightly/extract` for extraction/WASI checks so existing `rust2-ffi --out ...` and `--baseline` workflows stay unchanged, and moving `ffi/tests` out of `nightly/Cargo.toml` into root stable `ffi/tests`), and delete the remaining monolith code in `ffi/src/` and `ffi/release/package.py` + `test_package.py` + `central.sh` + `consume-swift.sh`.

## Required

- [Delete C#/Unity and React Native targets from rust2-ffi](/quest/m0/delete-unused-ffi-targets.md) - removes React Native before splitting the remaining JS/TS backends
- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides stable `rust2-c` used by `rust2-wasm`
- [Split direct-FFI backends into stable rust2-py and rust2-kt crates](/quest/m1/ffi-split/direct-bindings.md) - ensures Python and Kotlin are extracted before retiring `ffi/src/` and `ffi/release/package.py`
