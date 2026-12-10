# [M] Spike: JSPI for synchronous Rust I/O over async Web APIs

## Goal

Measure WebAssembly JavaScript Promise Integration (JSPI, Baseline in Chrome 137+, Firefox 153+, Safari 27+) on `rust2-wasm` by prototyping a synchronous Rust `Read`/`Seek` (`std_foreign_reader`) and blocking foreign callback suspending on browser `Promise`s (`ReadableStream`, `fetch`, or OPFS), comparing suspension overhead, memory usage, and `.wasm` size against `rt.ts`'s existing first-poll `Call` path (`pending()` at `ffi/runtime/rt.ts:1538`) and delivering a go/no-go recommendation for adopting JSPI in `rust2-wasm`.

Non-goals: replacing `rt.ts`'s synchronous first-poll `Call` path for already-ready async Rust futures, shipping JSPI in production bindings before the spike reports, or enabling JSPI in `rust2-ts` (which has no WASM stack to suspend).

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Run a measured spike in `m2` (moved from `m1/web/` on 2026-12-10 as a pure research spike) before committing to JSPI ABI changes in `rust2-wasm` (rejected: direct implementation without a spike; keeping speculative spikes in `m1`).

What the spike measures and answers:

- Prototype `WebAssembly.Suspending` imports and `WebAssembly.promising` exports on a `wasm32-wasip1` fixture exercising `std_foreign_reader` (`Read` + `Seek`) over async Web Streams / `Promise`-returning readers without Asyncify or rewriting Rust to `async`.
- Measure per-suspension latency, un-suspended fast-path overhead, stack memory footprint, and `.wasm` size delta against `rt.ts`'s first-poll `Call` baseline across Chromium, Firefox, WebKit, Node 24, Deno, and Bun.
- Test edge cases: re-entrancy across suspended stacks, cancelling a suspended call, JS rejection inside a `Suspending` import, and interaction with `rt.ts`'s scratch stack (which cannot be shared across concurrent suspended calls without per-call stack frames).
- Record findings and a concrete recommendation (adopt for blocking foreign traits/IO, scope limits, or drop) in `bench/ffi/`.
