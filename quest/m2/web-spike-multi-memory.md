# [M] Spike: WebAssembly Multi-Memory for FFI scratch and cross-module zero-copy std.Bytes

## Goal

Measure WebAssembly Multi-Memory on `wasm32-wasip1` for (a) isolating `rt.ts`'s FFI scratch stack in a dedicated non-growing linear memory so Rust heap `memory.grow` never detaches FFI `DataView` views, and (b) importing a shared `WebAssembly.Memory` across two `rust2-wasm` exports so `std.Bytes` crosses between two packages with zero copy (eliminating the cross-instance copy introduced in `#1358`), producing a measured go/no-go report.

Non-goals: shipping Multi-Memory in production bindings before the spike validates `rustc`/`wasm-ld` codegen and browser compatibility, or breaking single-memory fallback if any tested engine lacks support.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Run a measured Multi-Memory spike in `m2` (moved from `m1/web/` on 2026-12-10 as a pure research spike) before committing to ABI changes (rejected: direct implementation without a spike; keeping speculative spikes in `m1`).

What the spike measures and answers:

- Verify `rustc` / LLVM / `wasm-ld` support for `+multimemory` on our pinned toolchain and `wasm32-wasip1`, checking whether Rust glue can cleanly address a second imported/exported linear memory without brittle custom post-processing.
- Prototype (1) a fixed FFI scratch memory avoiding `dv()` detachment checks on every call, and (2) a shared `WebAssembly.Memory` backing `std.Bytes` slabs passed between two independent `rust2-wasm` instances.
- Measure per-call latency, cross-module `std.Bytes` throughput (100 B, 4 KiB, 64 KiB, 1 MiB), and `.wasm` size across Chromium, Firefox, WebKit, Node, Deno, and Bun.
- Evaluate safety and isolation when one of two modules sharing a buffer memory traps or calls `unload()`, and record a clear go/no-go recommendation in `bench/ffi/`.
