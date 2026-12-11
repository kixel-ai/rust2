# [M] Spike: externref and JS String Builtins for opaque handles and string crossings

## Goal

Measure WebAssembly `externref` and JS String Builtins on `rust2-wasm` for holding opaque JavaScript objects and callbacks (`WebTransport`, `VideoFrame`, closures) natively without `rt.ts` integer token maps, and passing/reading JS strings across the WASM boundary without redundant UTF-8/UTF-16 linear-memory copies, delivering a measured go/no-go report across Chromium, Firefox, WebKit, Node, Deno, and Bun.

Non-goals: introducing `wasm-bindgen` or a post-build binary rewriter ([ffi/README.md](/ffi/README.md#typescript-web) aims for zero post-processing after `cargo build` on the default build), or adopting WasmGC for Rust heap types.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Run a measured `externref` and JS String Builtins spike in `m2` (moved from `m1/web/` on 2026-12-10 as a pure research spike) before changing `rust2-wasm`'s ABI (rejected: direct implementation without a spike; keeping speculative spikes in `m1`).

What the spike measures and answers:

- Check what `rustc` + `wasm-ld` natively emit for `externref` tables/parameters/returns (note `reference-types` is already enabled by default on `wasm32`, per `ffi/moq/bench/caller/size.ts:119`) and `wasm:js-string` builtins (`compileStreaming` with `{ builtins: ["js-string"] }`) on `wasm32-wasip1` with zero post-build CLI steps.
- Benchmark callback/closure invocation and string-heavy `bench/ffi` workloads (`&str` in, `String` out, repeated small strings, large strings) against current `TextEncoder`/`TextDecoder` + token-map glue in Chromium, Firefox, WebKit, Node, Deno, and Bun.
- Evaluate lifetime/GC interaction between Rust `Drop` (dropping an `externref` table slot) and `rt.ts`'s nursery/`unload()`, and record a concrete go/no-go recommendation in `bench/ffi/`.
