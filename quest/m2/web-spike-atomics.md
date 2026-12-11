# [M] Spike: Opt-in +atomics WASM threads and Atomics.waitAsync under crossOriginIsolated

## Goal

Prototype an opt-in `+atomics` `wasm32` build mode using `SharedArrayBuffer`, a Web Worker thread pool, and main-thread `Atomics.waitAsync` waking when `globalThis.crossOriginIsolated === true` (with automatic capability-checked fallback to the single-threaded/Worker-proxy build when not isolated), measuring `std::thread::spawn` / `rayon` throughput, `Atomics.waitAsync` future-waking latency, `rt.ts` `SharedArrayBuffer` constraints, and packaging cost in a go/no-go report.

Non-goals: making COOP/COEP headers mandatory for `rust2-wasm` packages, or shipping a dual-binary npm package layout before the spike reports.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Run a separate opt-in `+atomics` and `Atomics.waitAsync` spike in `m2` (moved from `m1/web/` on 2026-12-10 as a pure research spike) beside the COOP/COEP-free `<pkg>/worker` proxy (rejected: dropping `+atomics` entirely; requiring COOP/COEP headers for all web packages; keeping speculative spikes in `m1`).

What the spike measures and answers:

- Evaluate building the generated glue crate with `+atomics` (`bulk-memory` is already on by default on `wasm32`, per `ffi/moq/bench/caller/size.ts:113`; test `wasm32-wasip1-threads` or `-Zbuild-std`) and measure build time, `.wasm` size delta, and package-size impact of shipping an optional threaded binary beside the default one.
- Verify `rt.ts` adjustments required when `memory.buffer` is a `SharedArrayBuffer` (specifically `TextDecoder.decode` rejecting shared views, non-transferable views, and `Uint8Array<ArrayBuffer>` copy semantics).
- Benchmark (1) parallel CPU work (`std::thread::spawn` / `rayon`) across Web Workers, and (2) main-thread `Atomics.waitAsync` waking of Worker-hosted Rust futures compared against `MessagePort` waking in [worker-proxy](/quest/m1/web/worker-proxy.md) across Chromium, Firefox, and WebKit.
- Record findings and a clear go/no-go recommendation in `bench/ffi/`.
