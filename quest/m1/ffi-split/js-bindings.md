# [L] Split JS/TS FFI backends into stable rust2-wasm, rust2-node, and rust2-rn over rust2-js

## Goal

Extract the shared TypeScript surface generator (`web.rs`, `js.rs`, `@rust2/std` helpers) into a stable `rust2-js` library crate, split Web WASM, Node-API, and React Native JSI into separate stable crates (`rust2-wasm`, `rust2-node`, `rust2-rn`), and reduce `rust2-ffi` to a thin umbrella CLI orchestrating `rust2-extract` and the selected per-language crates.

Non-goals: merging `rust2-ts` with `rust2-wasm` (they remain separate binaries sharing `@rust2/std`), or changing the generated TypeScript API surface.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ split into separate `rust2-wasm`, `rust2-node`, and `rust2-rn` crates over a small shared `rust2-js` library (rejected: one combined `rust2-js` package covering all three).

- `rust2-js` owns shared TypeScript type/signature emission over `rust2-ir` and `@rust2/std`.
- `rust2-wasm` owns Web/WASM binding + `wasm32-wasip1` glue generation (`rt.ts`, `web.rs` glue, npm/JSR packaging), delegating the nightly `rustc`-dependent caller-sized relinker (when requested) to `rust2-extract` so `rust2-wasm` itself compiles on stable Rust.
- `rust2-node` owns Node-API glue + `rt.node.ts` + npm prebuild packaging (standalone on stable Rust, decoupled from `rust2-c`'s C-ABI glue where appropriate).
- `rust2-rn` owns React Native JSI C++ TurboModule generation (`jsi.rs`, `rt.jsi.hpp`, `rt.rn.ts`) and iOS/Android packaging.
- Turn `rust2-ffi` into a thin umbrella CLI (so existing `rust2-ffi --out ...` workflows keep working seamlessly) and retire the remaining monolith code in `ffi/src/` and `ffi/release/package.py`.

## Required

- [Extract stable rust2-ir and rust2-extract](/quest/m1/ffi-split/ir-and-extract.md) - provides stable `rust2-ir` and `api.json`
- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides stable `rust2-c` used by `rust2-wasm` and `rust2-rn`
- [Per-language std binding packages](/quest/m1/ffi-rs/std-packages/README.md) - completes shared std package wiring first
