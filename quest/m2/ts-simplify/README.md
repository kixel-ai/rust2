# Simplify rust2-ts into a pure safe-Rust DOM and Web-API translator

## Goal

Refocus and dramatically slim `rust2-ts` around its real browser advantage (thin safe-Rust orchestration/state-machine layers glued directly between WebTransport, WebCodecs, WebGPU, and DOM APIs without WASM context switches): delete the CPU micro-optimization passes and raw-pointer-dereference/union/`std::alloc`/copy-fixpoint machinery, prune unused exotic `std` mirrors from `ts/runtime/`, use a fast internal safe-Rust value/box model with runtime-checked `@rust2/std` `Ref<T>`/`RefMut<T>` only at crate boundaries, keep `rust2-ts` and `rust2-wasm` strictly as separate binaries (no silent or automatic WASM fallback), and reframe the WASM gate benchmark around realistic DOM/Web-API pipelines rather than integer parsing.

Non-goals: automatic or CLI `--wasm` fallback inside `rust2-ts` (which would weaken safe-Rust purity as a forcing function), breaking safe-Rust lowerings (`as_chunks_mut`, `static`, `slice::from_mut`, `ptr::eq`, `SmallVec`, `HashTable`, `BinaryHeap`), beating LLVM on pure CPU integer/codec loops, or shipping prebuilt `rust2-ts` releases before this simplification lands.

## Plan

Auditing `ts/` on 2026-12-04 found 90.1k LOC (60.4k Rust + 29.7k hand-ported TS runtime) driven by two goals that conflict with MoQ's actual browser architecture: chasing LLVM on pure integer/varint parsing (~6.3k LOC in `fuse.rs`, `scalar.rs`, `encode.rs`, `inline.rs`) and emulating raw-pointer dereference/provenance and whole-program `Copy` aliasing (`pointer.rs`, `origin.rs`, `copy.rs`, `alloc.rs`, `unions.rs`), plus full-`std` mirroring that caused +380/-302 lines of churn across 36 files in a single 4-week nightly bump.

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`):

- ✅ **Pure safe-Rust forcing function, separate binaries:** keep `rust2-ts` and `rust2-wasm` as separate binaries always, with no automatic or CLI `--wasm` fallback inside `rust2-ts`. Unsupported raw-pointer dereference, `union`, and `std::alloc` stay compile errors at their spans; when a browser app wants both, it compiles its DOM/glue crates with `rust2-ts` and its `unsafe`/compute crates with `rust2-wasm`, interoperating cleanly at JS crate boundaries over shared `@rust2/std` types (rejected: `--wasm <crate>` CLI flag inside `rust2-ts`; `[package.metadata.rust2]` in `Cargo.toml`; keeping `ts.toml` as a WASM fallback manifest).
- ✅ **Internal fast value/box model + boundary-only `Ref<T>`/`RefMut<T>`:** inside translated safe Rust, `rustc` already proves non-aliasing and exact drop order, so `!Copy` structs/collections mutate directly in place, `Copy` aggregates use recursive per-type deep copy helpers (deleting `copy.rs`'s whole-program fixpoint), address-taken local primitives/enums use lightweight `{ v }` boxes, and non-local `&mut` targets use object/key or element places (retaining safe `slice::from_mut`, `static`, `as_chunks_mut`, and `ptr::eq` lowerings). Runtime-checked `Ref<T>` / `RefMut<T>` from `@rust2/std` apply only at public crate boundaries (rejected: keeping `copy.rs`/pointer-deref/optimizer passes; paying runtime borrow checks on every internal call).
- ✅ **Prune unused exotic `std` mirrors:** remove `LinkedList`, `std::alloc`, `Location::caller` stack paths, and raw-pointer `WeakMap`/`Proxy` helpers while keeping the safe DOM/MoQ subset (`Option`, `Result`, `Vec`, `Bytes`, `String`, `HashMap`, `HashTable`, `BTreeMap`, `BinaryHeap`, `SmallVec`, `async`/coroutines, `tokio::sync`, `bindgen/`, core iterators) (rejected: keeping every exotic `std` mirror).
- ✅ **DOM-boundary gate benchmark & pause `ts-release`:** reframe [the WASM gate](/quest/m2/wasm/README.md) around realistic WebTransport/WebCodecs/WebGPU JS-boundary pipelines instead of CPU integer parsing, and gate [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) on this simplification epic so prebuilt binaries do not lock in the 90k-LOC design (rejected: keeping `ts-release` running in parallel; judging `rust2-ts` on integer parsing). This supersedes m2's 2026-11-12/2026-11-18 pre-gate CPU performance-pass decisions, rules 3 and 5 of `quest/m3/README.md`'s unsafe policy (keeping rule 2 for safe wrappers over `std` and common crates), and `AGENTS.md`'s runtime-check exception for `unsafe` pointers in `rust2-ts`.

## Related

- [rust2-wasm gate](/quest/m2/wasm/README.md) - reframed around DOM/Web-API boundary pipelines
- [Prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) - waits on this simplification epic
