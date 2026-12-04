# [L] Prune exotic std mirrors in rust2-ts and share @rust2/std boundary Ref/RefMut types

## Goal

Prune unused exotic `std` mirrors from `ts/src/lower/` and `ts/runtime/` (`LinkedList`, `std::alloc`, `Location::caller` stack-path parsing, `rs/alloc.ts`, and unused panic-hook location tables) while retaining every safe `std`/ecosystem mirror that `moq`'s model and codec fixtures depend on (`smallvec`, `hashbrown::HashTable`, `BinaryHeap`) and keeping the `LONE`/`sliceOfPlace` backing retained by [cut-opts-and-unsafe](/quest/m1/ts-simplify/cut-opts-and-unsafe.md), align `rust2-ts`'s public crate-boundary types (`Bytes`, `Duration`, `u64`/`u128`, `Ref<T>`, `RefMut<T>`, `Symbol.dispose`) with `@rust2/std` so separate `rust2-ts` and `rust2-wasm` outputs interoperate seamlessly, and add a `FinalizationRegistry` safety net for forgotten `using` / `[Symbol.dispose]` at the JS boundary.

Non-goals: adding runtime borrow checks to internal translated calls (internal code stays unchecked using `rustc`'s borrow proofs), removing `smallvec`, `HashTable`, or `BinaryHeap` (reached by `kio`, `hashlink`, and `codec`), or adding automatic/CLI WASM fallback inside `rust2-ts`.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ prune unused exotic `std` mirrors to cut the 6-week nightly diff tax, keep runtime-checked `Ref<T>`/`RefMut<T>` strictly at public crate boundaries over `@rust2/std` (using branded TS types so `Ref<T>` exposes only `&self` methods and `RefMut<T>` exposes `&self` + `&mut self`), and keep `rust2-ts` and `rust2-wasm` as separate binaries interoperating through `@rust2/std` (rejected: keeping every exotic `std` mirror; automatic WASM fallback).

- **Prune `ts/src/lower/` and `ts/runtime/`:** keep the safe DOM/MoQ subset (`Option`, `Result`, `Vec`, `Bytes`/`Uint8Array`, `String`/`str`, `HashMap`, `HashTable`, `BTreeMap`, `BinaryHeap`, `SmallVec`, `Duration`, `async`/coroutines, `tokio::sync`, `bindgen/` Web APIs, core iterators, and the `LONE`/`sliceOfPlace` one-element safe slice backing kept by `cut-opts-and-unsafe`) and delete unused exotic mirrors (`LinkedList`, `rs/alloc.ts`, `Location::caller` source-path parsing, and `rs/hook.ts`/`rs/location.ts` where unneeded), refusing removed items loudly at their spans.
- **Share `@rust2/std` at public crate boundaries:** emit public boundary signatures using `@rust2/std`'s TypeScript 7.0 native surface ([ts.md](/quest/m1/ffi-native-surfaces/ts.md)): zero-`as` smart constructors (literal + `try*`), checked read-only byte views (`Bytes` / `ReadonlyBytes`) and `DeepReadonly`, branded `Owned<T> <: RefMut<T> <: Ref<T>` with `out` / `in out` variance, Rank-2 `ScopedRef<T, S>` `with*` helpers, `std.Result` + `std.tryRun`/`std.scoped`, `std.match`, and `Symbol.dispose`, preserving every consuming call's normal return type and async contract (ordinary `void` for synchronous unit-returning exports, checked at runtime via `Status::Moved`) while keeping internal translated calls direct and unchecked.
- **Boundary drop safety:** attach a `FinalizationRegistry` leak check/fallback for dropping objects exported to JS callers so forgetting `using` does not silently leave channels open or locks held forever.
- Add an integration test where a `rust2-ts`-translated crate and a `rust2-wasm`-exported crate exchange `std.Bytes` and handles through `@rust2/std` in one JS program.

## Required

- [Cut rust2-ts CPU micro-opt, raw-pointer-deref, and copy-fixpoint passes](/quest/m1/ts-simplify/cut-opts-and-unsafe.md) - removes raw-pointer-deref and optimizer code first
- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s TypeScript 7.0 `Ref`/`RefMut`/`Owned`, `ScopedRef`, `ReadonlyBytes`, and zero-`as` smart-constructor boundary contract
