# rust2-wasm: crate-split benchmarking and browser delivery

## Goal

Keep [rust2-ffi](/ffi/README.md)'s `wasm32-wasip1` web target as `moq`'s shipping browser route for compute/`unsafe` crates (no attributes, no config, no wasm-bindgen; loads in browsers, Node, Bun, and Deno), and produce one measured report in Chrome and Firefox comparing `rust2-wasm`, simplified `rust2-ts`, and hand-written `@moq/net` on [dom-boundary-bench](/quest/m2/wasm/dom-boundary-bench.md) (and supporting codec routes) across latency, CPU time, cold start, and shipped Brotli bytes to guide which `moq` crates stay in `rust2-wasm` vs `rust2-ts`.

Non-goals: deciding whether `rust2-ts` survives as a project (the 2026-11-09 kill-switch was retired on 2026-12-10; `rust2-ts` stays as the safe-Rust DOM/orchestration translator alongside `rust2-wasm`), caller-sized relinking (dropped 2026-12-10 in favor of per-crate `moq-packages`), or moving `moq-net`'s WebTransport adapter work into `rust2` without a `moq` plan.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog and portfolio audits):
- ✅ **Retire the old `rust2-ts` kill-switch and drop caller-sized relinking (`#1280`):** keep `rust2-ts` for pure safe-Rust DOM/orchestration crates and `rust2-wasm` for compute/`unsafe` crates sharing `@rust2/std` ABI 2 (`std.Call<T>` for async, `ReadonlyBytes` for `&[u8]`, standalone `Uint8Array<ArrayBuffer>` for owned byte copies, free-function module-per-type API). Refocus this epic on [dom-boundary-bench](/quest/m2/wasm/dom-boundary-bench.md), drop caller-sized relinking (accepting per-crate `moq-packages`'s `1,642 KiB` brotli net-only default instead of building relinking machinery for the further `1,074 KiB` subscriber / `498 KiB` codec savings in `/bench/ffi/caller-size.md`), move [kio-timers](/quest/m1/web/kio-timers.md) to `m1/web/`, and ungate [ts-wasm-bindgen](/quest/m2/ts-wasm-bindgen.md) into `m2` (rejected: keeping `m2/wasm` as a kill-switch gating `ts-release/publish.md`; keeping caller-sized relinking `#1280`; keeping `ts-wasm-bindgen` in `m3`).

Settled design facts:
- **Target (`wasm32-wasip1`):** WASI imports are answered in `rt.ts` using Web APIs (`performance.now`, `crypto.getRandomValues`), keeping `getrandom` and `std::time` working without `wasm-bindgen`; web tests run on Node/Deno in `just ffi test` and in headless Chromium/Firefox nightly via `just ffi browsers`.
- **WebTransport adapter for running `moq-net` end-to-end in a browser:** `rust2-wasm` refuses `wasm-bindgen` browser imports on `wasm32-wasip1`; `moq-net` browser wiring either bridges WebTransport from JS/TS (`rust2-ts` / `@moq/net`) or takes a sans-IO transport adapter planned in `moq-dev/moq` (tracked as a `moq` boundary decision, not blocking `dom-boundary-bench`).
