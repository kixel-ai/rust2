# [M] Align rust2-ts public crate boundaries with @rust2/std

## Goal

Align `rust2-ts`'s public crate-boundary types (`Bytes`, `ReadonlyBytes`, non-slab transferable `Uint8Array<ArrayBuffer>`, `Duration`, `u64`/`u128`, `Ref<T>`, `RefMut<T>`, `Owned<T>`, `ScopedRef<T, S>`, `std.Result`, `std.Call<T>` for exported `async fn`s, and `Symbol.dispose` with `FinalizationRegistry` leak checks) with `@rust2/std` so separate `rust2-ts` and `rust2-wasm` outputs interoperate seamlessly in one JS program.

Non-goals: adding runtime borrow checks to internal translated calls (internal code stays unchecked using `rustc`'s borrow proofs), pruning exotic `std` mirrors (done in `prune-exotic-std`), or adding automatic/CLI WASM fallback inside `rust2-ts`.

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Share `@rust2/std` ABI 2 at `rust2-ts` public crate boundaries while keeping internal translated calls direct and unchecked.
- ✅ Emit standalone non-slab `Uint8Array<ArrayBuffer>` at `rust2-ts` crate boundaries for owned byte returns (never exposing views into `ts/runtime/rs.ts:2138`'s 8 KiB `SLAB`, whose `.buffer` detaches sibling `Vec<u8>`s if transferred via `postMessage`), return borrowed `&[u8]` as `ReadonlyBytes`, and wrap exported `async fn`s in `std.Call<T>` (with `.cancel()` and `.withSignal(signal)`) so `rust2-ts` and `rust2-wasm` expose one TypeScript boundary contract (rejected: exposing slab views as transferable `Uint8Array<ArrayBuffer>`; leaving `rust2-ts` async exports as `rs.Future<T>`).

Implementation and verification:
- Emit public boundary signatures using `@rust2/std`'s TypeScript 7.0 surface ([ts.md](/quest/m1/ffi-native-surfaces/ts.md), [ts-ergonomics.md](/quest/m2/ffi-ergonomics/ts-ergonomics.md), and [ts-platform-ergonomics.md](/quest/m1/web/ts-platform-ergonomics.md)): zero-`as` smart constructors (literal + `try*`), `ReadonlyBytes` for borrowed `&[u8]`, standalone non-slab `Uint8Array<ArrayBuffer>` for owned byte arrays, `DeepReadonly`, branded `Owned<T> <: RefMut<T> <: Ref<T>` with `out` / `in out` variance, Rank-2 `ScopedRef<T, S>` `with*` helpers, `std.Result` + `std.tryRun`/`std.scoped`, `std.Call<T>` for exported `async fn`s, `std.match`, and `Symbol.dispose`.
- Attach a `FinalizationRegistry` leak check/fallback for dropping objects exported to JS callers so forgetting `using` does not silently leak channels or locks.
- Add an integration test where a `rust2-ts`-translated crate and a `rust2-wasm`-exported crate exchange `std.Bytes`, transferable `Uint8Array<ArrayBuffer>`, `std.Call<T>`, and handles through `@rust2/std` in one JS program, including a `postMessage` transfer test verifying no sibling `Vec<u8>` is detached.

## Required

- [Benchmark rust2-ts vs rust2-wasm on DOM and Web-API boundary pipelines](/quest/m4/wasm/dom-boundary-bench.md) - measures real browser boundary pipelines before wiring `@rust2/std` crate boundaries in `rust2-ts`
- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s `Ref`/`RefMut`/`Owned` and `ReadonlyBytes` boundary contract
- [TypeScript ergonomics](/quest/m2/ffi-ergonomics/ts-ergonomics.md) - defines `ScopedRef`, smart constructors, `std.tryRun`/`std.scoped`, and `std.match`
- [Core Web Platform and TypeScript boundary ergonomics](/quest/m1/web/ts-platform-ergonomics.md) - defines `std.Call.withSignal` and transferable `Uint8Array<ArrayBuffer>`
