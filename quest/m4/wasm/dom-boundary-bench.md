# [M] Benchmark rust2-ts vs rust2-wasm on DOM and Web-API boundary pipelines

## Goal

Build and measure a realistic browser DOM/Web-API pipeline benchmark (`WebTransport` chunk stream -> MoQ framing/state machine -> `WebCodecs` `EncodedVideoChunk`/`VideoFrame` -> `WebGPU`/Canvas, plus a controlled JS-object/Promise/Uint8Array boundary-crossing harness) in Chromium and Firefox comparing current `rust2-ts`, `rust2-wasm`, and hand-written `@moq/net` on end-to-end latency, CPU time, shipped Brotli bytes, and cold start, guiding which `moq` crates use `rust2-ts` vs `rust2-wasm` in [m4/wasm](/quest/m4/wasm/README.md).

Non-goals: optimizing `rust2-ts` to beat WASM on pure CPU integer/varint loops.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ reframe the WASM gate around DOM/WebTransport/WebCodecs/WebGPU boundary workloads (where WASM pays linear-memory copies, handle-table lookups, and JS Promise/Waker hops between browser-native subsystems) instead of CPU integer parsing (rejected: judging `rust2-ts` on integer-parsing microbenchmarks).

Decided 2026-12-12 (maintainer, in `rust2`): ✅ move this benchmark and all `rust2-ts` work into `m4` as an additive stretch goal so `moq` ships on `rust2-wasm` first; within `m4`, this benchmark still runs ahead of [ts-simplify](/quest/m4/ts-simplify/README.md), [ts-release](/quest/m4/ts-release/README.md), and [web-types](/quest/m4/web-types/README.md) so `rust2-ts` boundary, release, and web-type work waits on real DOM/Web-API measurements rather than the reverse.

- Implement a realistic browser pipeline workload (and deterministic headless-Chromium/Firefox harness) exercising frequent JS/Web-API object, `Uint8Array`, and `Promise` crossings across thin Rust state-machine/framing glue.
- Measure all three routes (current `rust2-ts`, `rust2-wasm`, and hand-written TypeScript) on end-to-end frame latency, CPU time, cold start, and shipped Brotli bytes.
- Record the results in `bench/ffi/README.md` / `nightly/ts/README.md` so [m4/wasm](/quest/m4/wasm/README.md) settles crate-split guidance and gates [ts-simplify](/quest/m4/ts-simplify/README.md) on realistic workloads.

## Waiting

- Maintainer: Chromium 158 rejected the loopback WebTransport handshake with both stock aioquic and newer HTTP/3 session settings. Firefox completed the pipeline and both browsers completed replay. How should the Chromium run proceed?
  - Diagnose Chromium negotiation with `/quest-advice` and a browser network trace (Recommended) - retain the real WebTransport requirement and identify the mismatch before changing the publisher
  - Replace the fixture publisher with web-transport-quinn - reuse the MoQ transport stack at the cost of another build and without evidence that changing servers fixes Chromium

## Related

- [Align rust2-ts public crate boundaries with @rust2/std](/quest/m4/ts-simplify/prune-std-and-boundary-ref.md) - waits on this benchmark's results before aligning `@rust2/std` boundaries
