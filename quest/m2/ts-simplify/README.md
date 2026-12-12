# Simplify rust2-ts into a pure safe-Rust DOM and Web-API translator

## Goal

Finish slimming `rust2-ts` around its browser advantage (thin safe-Rust orchestration/state-machine layers glued directly between WebTransport, WebCodecs, WebGPU, and DOM APIs without WASM context switches): align public crate boundaries with `@rust2/std` (`Ref<T>`, `RefMut<T>`, `ReadonlyBytes`, non-slab transferable `Uint8Array<ArrayBuffer>`, `std.Call<T>`, `Symbol.dispose`), and keep `rust2-ts` and `rust2-wasm` strictly as separate binaries (no silent or automatic WASM fallback).

Non-goals: automatic or CLI `--wasm` fallback inside `rust2-ts`, breaking safe-Rust lowerings (`as_chunks_mut`, `static`, `slice::from_mut`, `ptr::eq`, `SmallVec`, `HashTable`, `BinaryHeap`), beating LLVM on pure CPU integer/codec loops, or shipping prebuilt `rust2-ts` releases before this simplification lands.

## Plan

`cut-opts-and-unsafe` already merged (deleting `fuse.rs`, `scalar.rs`, `encode.rs`, `inline.rs`, `origin.rs`, `unions.rs`, `alloc.rs`, and the whole-crate copy fixpoint, trimming `ts/` from 90.1k to 76.8k LOC), and so did `prune-exotic-std` (deleting `LinkedList`'s lowering and runtime, which translation now refuses, and the runtime's dead `std::alloc` allocator).

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Pure safe-Rust forcing function, separate binaries:** keep `rust2-ts` and `rust2-wasm` as separate binaries sharing `@rust2/std` at crate boundaries; unsupported raw-pointer dereference, `union`, and `std::alloc` stay compile errors at their spans.
- ✅ **Gate remaining `rust2-ts` boundary work on `dom-boundary-bench` (updated 2026-12-12):** [dom-boundary-bench](/quest/m1/wasm/dom-boundary-bench.md) promoted to [m1/wasm](/quest/m1/wasm/README.md) unblocked, and this epic moved to `m2` so [prune-std-and-boundary-ref](/quest/m2/ts-simplify/prune-std-and-boundary-ref.md) and [m2/ts-release](/quest/m2/ts-release/README.md) wait on real browser boundary measurements (rejected: running `prune-std-and-boundary-ref` in `m1` before `dom-boundary-bench`).

## Related

- [rust2-wasm](/quest/m1/wasm/README.md) - holds `dom-boundary-bench`
- [Prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) - waits on this simplification epic
