# [L] Split JS/TS FFI backends into stable rust2-wasm, rust2-node, and rust2-rn over rust2-js

## Goal

Extract the shared TypeScript surface generator (`web.rs`, `js.rs`, `@rust2/std` helpers) into a stable `rust2-js` library crate, split Web WASM, Node-API, and React Native JSI into separate stable crates (`rust2-wasm`, `rust2-node`, `rust2-rn`), require the post-generation Web host import check on both umbrella and standalone `rust2-wasm` CLI paths independently of optional relinking, and reduce `rust2-ffi` to a thin umbrella CLI orchestrating `rust2-extract`, backend-level `lock.rs`/`reuse.rs`, and the selected per-language crates once all other backend splits have landed.

Non-goals: merging `rust2-ts` with `rust2-wasm` (they remain separate binaries sharing `@rust2/std`), or changing the generated TypeScript API surface.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ split into separate `rust2-wasm`, `rust2-node`, and `rust2-rn` crates over a small shared `rust2-js` library (rejected: one combined `rust2-js` package covering all three).

- `rust2-js` owns shared TypeScript type/signature emission over `rust2-ir` and `@rust2/std`.
- `rust2-wasm` owns Web/WASM binding + `wasm32-wasip1` glue generation (`rt.ts`, `web.rs` glue, npm/JSR packaging). Give `rust2-extract` a post-generation Web host import checker entry point (wrapping `ffi/src/wasm.rs`'s `rustc_driver` MIR walker so unsupported imports like `std::fs::metadata` fail at their Rust span as in `ffi/fixtures/lacks`), passing the generated Web runtime's supported WASI import allowlist into `rust2-extract` on every check so mixed `rust2-extract`/`rust2-wasm` versions can never accept an import the emitted runtime lacks. Invoke that nightly helper unconditionally from both the umbrella `rust2-ffi` path and standalone `rust2-wasm` invocations even when optional caller-sized relinking is disabled, keeping `rust2-wasm` itself on stable Rust.
- `rust2-node` owns Node-API glue + `rt.node.ts` + npm prebuild packaging on stable Rust.
- `rust2-rn` owns React Native JSI C++ TurboModule generation (`jsi.rs`, `rt.jsi.hpp`, `rt.rn.ts`) and iOS/Android packaging on stable Rust.
- Once `c-and-c-bindings`, `direct-bindings`, and this quest all land, turn `rust2-ffi` into a thin umbrella CLI (keeping `lock.rs` and `reuse.rs` above the generators so existing `rust2-ffi --out ...` and `--baseline` workflows stay unchanged) and retire the remaining monolith code in `ffi/src/` and `ffi/release/package.py`.

## Required

- [Extract stable rust2-ir and rust2-extract](/quest/m1/ffi-split/ir-and-extract.md) - provides stable `rust2-ir`, `api.json`, and Cargo handoff context
- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides stable `rust2-c` used by `rust2-wasm` and `rust2-rn`
- [Split direct-FFI backends into stable rust2-py and rust2-kt crates](/quest/m1/ffi-split/direct-bindings.md) - ensures Python and Kotlin are extracted before retiring `ffi/src/` and `ffi/release/package.py`
- [Per-language std binding packages](/quest/m1/ffi-rs/std-packages/README.md) - completes shared std package wiring first
