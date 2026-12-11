# Simplify rust2-ts into a pure safe-Rust DOM and Web-API translator

## Goal

Finish slimming `rust2-ts` around its browser advantage (thin safe-Rust orchestration/state-machine layers glued directly between WebTransport, WebCodecs, WebGPU, and DOM APIs without WASM context switches): prune remaining unused exotic `std` mirrors from `ts/runtime/`, align public crate boundaries with `@rust2/std` (`Ref<T>`, `RefMut<T>`, `ReadonlyBytes`, non-slab transferable `Uint8Array<ArrayBuffer>`, `std.Call<T>`, `Symbol.dispose`), and keep `rust2-ts` and `rust2-wasm` strictly as separate binaries (no silent or automatic WASM fallback).

Non-goals: automatic or CLI `--wasm` fallback inside `rust2-ts`, breaking safe-Rust lowerings (`as_chunks_mut`, `static`, `slice::from_mut`, `ptr::eq`, `SmallVec`, `HashTable`, `BinaryHeap`), beating LLVM on pure CPU integer/codec loops, or shipping prebuilt `rust2-ts` releases before this simplification lands.

## Plan

`cut-opts-and-unsafe` already merged (deleting `fuse.rs`, `scalar.rs`, `encode.rs`, `inline.rs`, `origin.rs`, `unions.rs`, `alloc.rs`, and the whole-crate copy fixpoint, trimming `ts/` from 90.1k to 76.8k LOC).

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Pure safe-Rust forcing function, separate binaries:** keep `rust2-ts` and `rust2-wasm` as separate binaries sharing `@rust2/std` at crate boundaries; unsupported raw-pointer dereference, `union`, and `std::alloc` stay compile errors at their spans.
- ✅ **Retire the old WASM kill-switch:** `rust2-ts` stays as the safe-Rust DOM/orchestration translator alongside `rust2-wasm` for compute/`unsafe` crates; [dom-boundary-bench](/quest/m2/wasm/dom-boundary-bench.md) moved to [m2/wasm](/quest/m2/wasm/README.md) so `m2/ts-release` waits only on `ts-simplify`'s actual code cleanup ([prune-exotic-std](/quest/m1/ts-simplify/prune-exotic-std.md) and [prune-std-and-boundary-ref](/quest/m1/ts-simplify/prune-std-and-boundary-ref.md)), not on a research benchmark.
- ✅ **Split pruning from `@rust2/std` boundary wiring:** [prune-exotic-std](/quest/m1/ts-simplify/prune-exotic-std.md) runs unblocked before the 2026-12-24 nightly bump while [prune-std-and-boundary-ref](/quest/m1/ts-simplify/prune-std-and-boundary-ref.md) aligns `@rust2/std` boundaries (including non-slab transferable `Uint8Array<ArrayBuffer>` and `std.Call<T>` for exported `async fn`s) once [ffi-native-surfaces/ts.md](/quest/m1/ffi-native-surfaces/ts.md) lands.

## Related

- [rust2-wasm](/quest/m2/wasm/README.md) - holds `dom-boundary-bench` and caller-sized relinking
- [Prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) - waits on this simplification epic
