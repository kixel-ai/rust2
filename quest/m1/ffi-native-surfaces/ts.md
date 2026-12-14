# [M] TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface

## Goal

Wire `Ref<T>` and `RefMut<T>` directly into `@rust2/std` and the split JS/TS crates (`rust2-js`, `rust2-wasm`, `rust2-node`, plus the shared boundary contract used by [ts-simplify](/quest/m4/ts-simplify/README.md)) over `std_ref`: brand `Owned<T> <: RefMut<T> <: Ref<T>` with explicit `out` / `in out` variance so owned object handles pass directly to `&T`/`&mut T` parameters with zero wrapper allocation, migrate `rust2-wasm` and `rust2-node` off legacy `Object::lent`/`Lender`, unify borrowed `&[u8]` returns on `ReadonlyBytes` (`Ref<[u8]>` with `.slice(): Uint8Array<ArrayBuffer>` and `std.copyBytes()`), return shared `&Record` as `DeepReadonly<R>` and `&str` as strict `Ref<str>`, and break `std.char` in place on unreleased ABI 2.

Non-goals: additive TypeScript ergonomics sugar (Rank-2 `ScopedRef` `with*` helpers, compile-time literal smart constructors, `std.tryRun` / `std.scoped` / `std.scopedAsync`, `std.match`, and trait disambiguation, moved to [ffi-ergonomics/ts-ergonomics.md](/quest/m2/ffi-ergonomics/ts-ergonomics.md)), lint rules (covered by [ts-disposable-lint](/quest/m2/ts-disposable-lint.md)), requiring mandatory branded wrappers on ordinary narrow integers ([kixel-ai/rust2#1624](https://github.com/kixel-ai/rust2/pull/1624)), dropping runtime `Status::Moved` / epoch checks, or changing `rust2-std`'s `std_ref` ABI.

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 and 2026-12-13 (maintainer, `/quest-plan` in `rust2`):
- ✅ Wire TS `Ref`/`RefMut` directly in the split JS/TS crates with `Owned<T> <: RefMut<T> <: Ref<T>` (skipping throwaway strict `.asRef()`/`.asMut()` on owned handles). After the 2026-12-13 native Node-API C-binding rewrite in [js-bindings](/quest/m1/ffi-split/js-bindings.md), `rust2-wasm` performs call-scoped null-lender `std_ref` handling in Web's JS FFI call adapter over `@rust2/std`, while `rust2-node` implements its `std_ref` handling natively inside its Node-API Rust glue (exposing accurate `.d.ts` `Owned`/`RefMut`/`Ref` types without JS call wrappers or a requirement to mirror Web's exact JS API shape). *(Node sequencing superseded pending `/quest-back` by the 2026-12-14 AFK split below.)*
- ✅ Unify `@rust2/std` ABI 2: return borrowed `&[u8]` as `ReadonlyBytes` (extending `Ref<[u8]>` with `.slice(): Uint8Array<ArrayBuffer>` + `std.copyBytes()`), and break `std.char` in place on unreleased ABI 2 to accept a single Unicode scalar string (dropping ABI-1 numeric `std.char(v: number)` and separate `std.charFrom`, keeping `std.charCode(n)` if numeric code-point construction is needed) (rejected: keeping ABI-1 `std.char(v: number)` + `std.charFrom`; keeping `Ref<[u8]>` with `.to_vec()`).
- ✅ Split additive TypeScript ergonomics (Rank-2 `ScopedRef`/`NoEscape` `with*` helpers, compile-time literal smart constructors, `std.tryRun`/`std.scoped`/`std.match`, and trait disambiguation) out to [ts-ergonomics](/quest/m2/ffi-ergonomics/ts-ergonomics.md) so this quest lands the minimal `std_ref` migration without blocking on [iterators.md](/quest/m1/ffi-refs/iterators.md).

Decided 2026-12-14 (afk, `/quest-afk`, `AFK (unsure)`): because the greenfield native Node-API rewrite moved out of [js-bindings](/quest/m1/ffi-split/js-bindings.md) into [node-native-api](/quest/m1/node-native-api.md) after this quest, both `rust2-wasm` and `rust2-node` migrate off legacy `Object::lent`/`Lender` onto `std_ref` here through their shared JS FFI call adapter over `@rust2/std`, and `node-native-api` later implements `std_ref` directly in native Node-API glue without touching legacy `Object::lent`/`Lender`.

Implementation:
- **Exact variance (`out` / `in out`), `Ref`/`RefMut`, & `ReadonlyBytes`:**
  - Define nominal `unique symbol` brands in `@rust2/std` with Rust's variance: covariant `Ref<out T>`, invariant `RefMut<in out T> extends Ref<T>`, and `Owned<T> extends RefMut<T>` (and covariant `Slice<out T>` vs invariant `SliceMut<in out T>`).
  - Owned object handles pass directly to `&T` and `&mut T` parameters (and `RefMut<T>` reborrows as `Ref<T>`) through a single function signature with zero wrapper allocation and no `.asRef()`/`.asMut()` call; migrate `rust2-wasm` and `rust2-node` off legacy `Object::lent`/`Lender` onto `std_ref` (the JS FFI call adapter produces a call-scoped null-lender `std_ref` for owned handles only at the FFI call boundary, never stored as a raw `std_ref`, and forwards an existing `Ref`/`RefMut`'s 4-word `std_ref` via a single field check). Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict Rust-owned `.asRef()` for all shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`) and `.asMut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md).
  - Return borrowed `&[u8]` (and borrowed `Bytes`) strictly as `ReadonlyBytes` (extending `Ref<[u8]>` with read-only members `length`, `at`, `slice(): Uint8Array<ArrayBuffer>` returning a fresh transferable copy, `subarray(): ReadonlyBytes`, and `[Symbol.iterator]`, with no `.buffer` and no mutators) plus `std.copyBytes()`. Never expose a writable `Uint8Array` alias for shared `&[u8]` borrows. Use `DeepReadonly<R>` for shared `&Record` views, and strict `Ref<str>` with explicit `.toString()` for `&str`.
- **ABI-2 `std.char` & typestate preservation:**
  - Keep check-once's classes ([kixel-ai/rust2#1624](https://github.com/kixel-ai/rust2/pull/1624)) and verify `std.char(s)` enforces a single Unicode scalar value (rejecting empty strings, multi-code-point strings, and lone UTF-16 surrogates `0xD800..=0xDFFF`).
  - Preserve each consuming `self` export's normal generated return type and async contract backed by runtime `Status::Moved` checks; preserve Rust phantom typestate type parameters where present.
- Verify with `tsc` negative compile-fail tests (`ReadonlyBytes` mutation and absence of `.buffer`/writable `subarray()`, `Ref<T>` mutation, `RefMut<T>` consumption) plus differential runtime tests in web and Node.

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value-node `.as_ref()`/`.as_mut()` runtime its shared value parameters take
- [reserve-commit](/quest/m1/ffi-refs/reserve-commit.md) - provides the consuming conversion of a value holding handles
- [non-send](/quest/m1/ffi-refs/non-send.md) - gives a borrow of a non-`Send` object a `std_ref` form, so its legacy lent handle has none left to keep
- [tuples-results-futures](/quest/m1/ffi-refs/tuples-results-futures.md) - gives tuple, `Result`-error, and future borrows a `std_ref` form, so their legacy forms have none left to keep
- [Split JS/TS FFI backends](/quest/m1/ffi-split/js-bindings.md) - provides the standalone `rust2-js`, `rust2-wasm`, and `rust2-node` crates

## Related

- [Rewrite rust2-node as a direct native Node-API binding](/quest/m1/node-native-api.md) - replaces Node's JS call adapter directly over the `std_ref` ABI this quest migrates onto
- [TypeScript ergonomics](/quest/m2/ffi-ergonomics/ts-ergonomics.md) - post-v1 Rank-2 `ScopedRef`, literal smart constructors, `std.tryRun`/`std.scoped`/`std.scopedAsync`, and `std.match`
