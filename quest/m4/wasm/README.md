# rust2-wasm: crate-split benchmarking and browser delivery

## Goal

Keep [rust2-ffi](/ffi/README.md)'s `wasm32-wasip1` web target as `moq`'s shipping browser route for compute/`unsafe` crates (no attributes, no config, no wasm-bindgen; loads in browsers, Node, Bun, and Deno), and produce one measured report in Chrome and Firefox comparing `rust2-wasm`, current `rust2-ts`, and hand-written `@moq/net` on [dom-boundary-bench](/quest/m4/wasm/dom-boundary-bench.md) (and supporting codec routes) across latency, CPU time, cold start, and shipped Brotli bytes to guide which `moq` crates stay in `rust2-wasm` vs `rust2-ts`.

Non-goals: deciding whether `rust2-ts` survives as a project (the 2026-11-09 kill-switch was retired on 2026-12-10; `rust2-ts` stays as the safe-Rust DOM/orchestration translator alongside `rust2-wasm`), caller-sized relinking (dropped 2026-12-10 in favor of per-crate `moq-packages`), or moving `moq-net`'s WebTransport adapter work into `rust2` without a `moq` plan.

## Plan

Decided 2026-12-10 and updated 2026-12-12 (maintainer, in `rust2`):
- ✅ **Ship `moq` with `rust2-wasm` first and defer `dom-boundary-bench` + `rust2-ts` to `m4` (while keeping caller-sized relinking `#1280` dropped):** `moq`'s shipping browser WASM work stays in `m1` (`m1/ffi-*`, `m1/web/*`, per-crate `moq-packages`'s `1,642 KiB` brotli net-only default instead of relinking machinery for `/bench/ffi/caller-size.md`). [dom-boundary-bench](/quest/m4/wasm/dom-boundary-bench.md) moves to `m4` ahead of [ts-simplify](/quest/m4/ts-simplify/README.md), [ts-release](/quest/m4/ts-release/README.md), [web-types](/quest/m4/web-types/README.md), and [ts-model](/quest/m4/ts-model/README.md) so `rust2-ts` and the crate-split benchmark it requires run as an additive stretch goal after `moq` ships on WASM.

Settled design facts:
- **Target (`wasm32-wasip1`):** WASI imports are answered in `rt.ts` using Web APIs (`performance.now`, `crypto.getRandomValues`), keeping `getrandom` and `std::time` working without `wasm-bindgen`; web tests run on Node/Deno in `just ffi test` and in headless Chromium/Firefox nightly via `just ffi browsers`.
- **WebTransport adapter for running `moq-net` end-to-end in a browser:** `rust2-wasm` refuses `wasm-bindgen` browser imports on `wasm32-wasip1`; `moq-net` browser wiring either bridges WebTransport from JS/TS (`rust2-ts` / `@moq/net`) or takes a sans-IO transport adapter planned in `moq-dev/moq` (tracked as a `moq` boundary decision, not blocking `dom-boundary-bench`).
