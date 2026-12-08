# [S] Enable +simd128 and +multivalue for wasm32-wasip1 web builds

## Goal

Enable Baseline post-MVP WebAssembly features (`+simd128` and `+multivalue`) for `rust2-ffi`'s `wasm32-wasip1` web builds and use multi-value returns in web glue where it reduces overhead or size for small scalar/pair returns, verified with size and performance benchmarks across Chromium, Firefox, WebKit, Node, Deno, and Bun.

Non-goals: enabling non-Baseline or speculative features (`+relaxed-simd` if WebKit/engine coverage lags, `+memory64`, `+exception-handling`, or `+atomics`, which has its own spike), or shipping flags that regress `.wasm` size or performance without clear measured gain.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Enable `+simd128` and `+multivalue` directly behind benchmarks in `m1` (rejected: implementing all 2026 WASM features without spikes; parking post-MVP features in `m3`).

Implementation and verification:

- Audit current `wasm32-wasip1` target features in `ffi/` glue, `ffi/release/package.py`, and `bench/ffi/`, and verify `+simd128` and `+multivalue` support across our tested runtimes (Chromium, Firefox, WebKit, Node, Deno, Bun).
- Evaluate glue shims where multi-value returns replace linear-memory scratch stack traffic for small pairs (such as `(ptr, len)` or scalar + status/tag returns) and check LLVM/rustc compatibility on `wasm32-wasip1`.
- Measure before/after `.wasm` stripped and Brotli size, cold start, and hot-path throughput (`bench/ffi` and codec/varint workloads), keeping only changes that earn their cost and documenting results in `bench/ffi/README.md` and `ffi/README.md`.
