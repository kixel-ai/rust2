# [S] Enable +simd128 for wasm32-wasip1 web builds

## Goal

Enable Baseline WebAssembly SIMD (`+simd128`) for `rust2-ffi`'s `wasm32-wasip1` web builds behind size and performance benchmarks across Chromium, Firefox, WebKit, Node, Deno, and Bun.

Non-goals: re-specifying features `rustc` already emits by default on `wasm32` (`multivalue`, `reference-types`, `bulk-memory`, `mutable-globals`, `nontrapping-float-to-int`, `sign-ext` per `ffi/moq/bench/caller/size.ts:108-121`), adopting unstable `extern "wasm"` multi-value glue ABIs (the glue toolchain is stable `1.98.1`), enabling non-Baseline features (`+relaxed-simd`, `+memory64`, `+exception-handling`, or `+atomics`), or shipping flags that regress `.wasm` size or performance without clear measured gain.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Enable `+simd128` directly behind benchmarks in `m1` (rejected: implementing all 2026 WASM features without spikes; parking post-MVP features in `m3`).

Implementation and verification:

- Audit `wasm32-wasip1` target features in `ffi/` glue, `ffi/release/package.py`, `ffi/moq/bench/caller/size.ts` (adding `--enable-simd` to Binaryen flags where needed), and `bench/ffi/`.
- Verify `+simd128` execution across all tested runtimes (Chromium, Firefox, WebKit, Node, Deno, Bun).
- Measure before/after `.wasm` stripped and Brotli size, cold start, and hot-path throughput (`bench/ffi` and codec/varint/byte-processing workloads), keeping `+simd128` only where it earns its cost and documenting results in `bench/ffi/README.md` and `ffi/README.md`.

## Related

- [Split JS/TS FFI backends](/quest/m1/ffi-split/js-bindings.md) - provides the standalone `rust2-wasm` crate
- [Port all 8 FFI target packagers to Rust and retire package.py](/quest/m1/repo-restructure/rust2-pack-targets.md) - migrates `ffi/release/package.py`'s Web packaging into `ffi/wasm`
