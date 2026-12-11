# rust2-wasm: crate-split benchmarking, caller-sized relinking, and browser delivery

## Goal

Keep [rust2-ffi](/ffi/README.md)'s `wasm32-wasip1` web target as `moq`'s shipping browser route for compute/`unsafe` crates (no attributes, no config, no wasm-bindgen; loads in browsers, Node, Bun, and Deno), and settle two concrete decisions with one measured report in Chrome and Firefox:
1. **Crate-split guidance:** compare `rust2-wasm`, simplified `rust2-ts`, and hand-written `@moq/net` on [dom-boundary-bench](/quest/m2/wasm/dom-boundary-bench.md) (and supporting codec routes) across latency, CPU time, cold start, and shipped Brotli bytes to guide which `moq` crates stay in `rust2-wasm` vs `rust2-ts`.
2. **Caller-sized relinking (`#1280`):** compare shipped bytes three ways (stock package, per-crate modules, and caller-sized relink exporting only names a bundle uses, [caller size](/bench/ffi/caller-size.md)) so the maintainer decides whether caller-sized relinking ships as an opt-in build mode.

Non-goals: deciding whether `rust2-ts` survives as a project (the 2026-11-09 kill-switch was retired on 2026-12-10; `rust2-ts` stays as the safe-Rust DOM/orchestration translator alongside `rust2-wasm`), or moving `moq-net`'s WebTransport adapter work into `rust2` without a `moq` plan.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit):
- ✅ **Retire the old `rust2-ts` kill-switch:** keep `rust2-ts` for pure safe-Rust DOM/orchestration crates and `rust2-wasm` for compute/`unsafe` crates sharing `@rust2/std` ABI 2 (`std.Call<T>` for async, `ReadonlyBytes` for `&[u8]`, standalone `Uint8Array<ArrayBuffer>` for owned byte copies, free-function module-per-type API). Refocus this epic on [dom-boundary-bench](/quest/m2/wasm/dom-boundary-bench.md) (moved here from `m1/ts-simplify/`) and the `#1280` caller-sized relinking decision, move [kio-timers](/quest/m1/web/kio-timers.md) to `m1/web/`, and ungate [ts-wasm-bindgen](/quest/m2/ts-wasm-bindgen.md) into `m2` (rejected: keeping `m2/wasm` as a kill-switch gating `ts-release/publish.md`; keeping `ts-wasm-bindgen` in `m3`).

Settled design facts:
- **Target (`wasm32-wasip1`):** WASI imports are answered in `rt.ts` using Web APIs (`performance.now`, `crypto.getRandomValues`), keeping `getrandom` and `std::time` working without `wasm-bindgen`; web tests run on Node/Deno in `just ffi test` and in headless Chromium/Firefox nightly via `just ffi browsers`.
- **Caller-sized relinking (`#1280`):** report matched-profile stock, per-crate, and caller-sized relinked Brotli sizes (`2,315 KiB` down to `498-1,074 KiB` in `/bench/ffi/caller-size.md`) plus cold start so the maintainer picks whether relinking ships (as an opt-in build mode or otherwise).
- **WebTransport adapter for running `moq-net` end-to-end in a browser:** `rust2-wasm` refuses `wasm-bindgen` browser imports on `wasm32-wasip1`; `moq-net` browser wiring either bridges WebTransport from JS/TS (`rust2-ts` / `@moq/net`) or takes a sans-IO transport adapter planned in `moq-dev/moq` (tracked as a `moq` boundary decision, not blocking `dom-boundary-bench` or `#1280`).

## Closes

- [#1280](https://github.com/kixel-ai/rust2/issues/1280)
