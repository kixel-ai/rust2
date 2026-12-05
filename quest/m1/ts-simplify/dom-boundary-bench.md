# [M] Reframe the rust2-ts vs rust2-wasm gate around DOM and Web-API boundary pipelines

## Goal

Build and measure a realistic browser DOM/Web-API pipeline benchmark (`WebTransport` chunk stream -> MoQ framing/state machine -> `WebCodecs` `EncodedVideoChunk`/`VideoFrame` -> `WebGPU`/Canvas, plus a controlled JS-object/Promise/Uint8Array boundary-crossing harness) in Chromium and Firefox comparing simplified `rust2-ts`, `rust2-wasm`, and hand-written `@moq/net` on end-to-end latency, CPU time, shipped Brotli bytes, and cold start, replacing integer-parsing microbenchmarks as the primary signal for [the WASM gate](/quest/m2/wasm/README.md).

Non-goals: optimizing `rust2-ts` to beat WASM on pure CPU integer/varint loops.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ reframe the WASM gate around DOM/WebTransport/WebCodecs/WebGPU boundary workloads (where WASM pays linear-memory copies, handle-table lookups, and JS Promise/Waker hops between browser-native subsystems) instead of CPU integer parsing (rejected: judging `rust2-ts` on integer-parsing microbenchmarks).

- Implement a realistic browser pipeline workload (and deterministic headless-Chromium/Firefox harness) exercising frequent JS/Web-API object, `Uint8Array`, and `Promise` crossings across thin Rust state-machine/framing glue.
- Measure all three routes (`rust2-ts` simplified, `rust2-wasm` stock and caller-sized relinked, and hand-written TypeScript) on end-to-end frame latency, CPU time, cold start, and shipped Brotli bytes.
- Record the results in `bench/ffi/README.md` / `ts/README.md` so [the WASM gate](/quest/m2/wasm/README.md) decides `rust2-ts`'s role on the workload it was actually designed for.

## Required

- [Prune exotic std mirrors in rust2-ts and share @rust2/std boundary Ref/RefMut types](/quest/m1/ts-simplify/prune-std-and-boundary-ref.md) - measures the simplified `rust2-ts` output over `@rust2/std`
