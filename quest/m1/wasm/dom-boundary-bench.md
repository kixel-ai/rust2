# [M] Benchmark rust2-ts vs rust2-wasm on DOM and Web-API boundary pipelines

## Goal

Build and measure a realistic browser DOM/Web-API pipeline benchmark (`WebTransport` chunk stream -> MoQ framing/state machine -> `WebCodecs` `EncodedVideoChunk`/`VideoFrame` -> `WebGPU`/Canvas, plus a controlled JS-object/Promise/Uint8Array boundary-crossing harness) in Chromium and Firefox comparing simplified `rust2-ts`, `rust2-wasm`, and hand-written `@moq/net` on end-to-end latency, CPU time, shipped Brotli bytes, and cold start, guiding which `moq` crates use `rust2-ts` vs `rust2-wasm` in [m1/wasm](/quest/m1/wasm/README.md).

Non-goals: optimizing `rust2-ts` to beat WASM on pure CPU integer/varint loops.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ reframe the WASM gate around DOM/WebTransport/WebCodecs/WebGPU boundary workloads (where WASM pays linear-memory copies, handle-table lookups, and JS Promise/Waker hops between browser-native subsystems) instead of CPU integer parsing (rejected: judging `rust2-ts` on integer-parsing microbenchmarks).

Decided 2026-12-12 (maintainer, `/quest-plan` milestone reshuffle): ✅ promote this benchmark unblocked into `m1` ahead of [ts-simplify](/quest/m2/ts-simplify/README.md) so `rust2-ts` boundary, release, and web-type work waits on real DOM/Web-API measurements rather than the reverse (rejected: keeping `dom-boundary-bench` in `m2` blocked on `ts-simplify`).

- Implement a realistic browser pipeline workload (and deterministic headless-Chromium/Firefox harness) exercising frequent JS/Web-API object, `Uint8Array`, and `Promise` crossings across thin Rust state-machine/framing glue.
- Measure all three routes (current `rust2-ts`, `rust2-wasm`, and hand-written TypeScript) on end-to-end frame latency, CPU time, cold start, and shipped Brotli bytes.
- Record the results in `bench/ffi/README.md` / `nightly/ts/README.md` so [m1/wasm](/quest/m1/wasm/README.md) settles crate-split guidance and gates [ts-simplify](/quest/m2/ts-simplify/README.md) on realistic workloads.

## Related

- [Align rust2-ts public crate boundaries with @rust2/std](/quest/m2/ts-simplify/prune-std-and-boundary-ref.md) - waits on this benchmark's results before aligning `@rust2/std` boundaries
