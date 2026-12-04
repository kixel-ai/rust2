# [M] TypeScript 7.0 native surface: Rank-2 scopes, literal smart constructors, Result/?, and branded Refs

## Goal

Upgrade `@rust2/std` and `rust2-ffi`'s TypeScript surface (web, Node, React Native, plus the shared boundary contract used by [ts-simplify](/quest/m1/ts-simplify/README.md)) to exploit TypeScript 7.0's type system with zero `as` casts ever required from callers: emit `asserts self is never` on synchronous `void`-returning consuming `self` functions, brand `Owned<T> <: RefMut<T> <: Ref<T>` with explicit `out` / `in out` variance so owned object handles pass directly to `&T`/`&mut T` parameters with zero wrapper allocation, enforce compile-time lifetime escape prevention on `with*` helpers via Rank-2 invariant `ScopedRef<T, S>` + `NoEscape<R, S>`, ship compile-time literal smart constructors alongside runtime `try*` constructors returning `std.Result`, add `ReadonlyBytes` / `DeepReadonly`, generator-based `std.tryRun` / `std.scoped` (`yield*` as `?` with LIFO drop), exhaustive `std.match`, `NoInfer<T>`, `const` type parameters, and collision-free trait disambiguation.

Non-goals: relying on `using` alone for drop safety (covered by [ts-disposable-lint](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md)), dropping runtime `Status::Moved` / epoch checks (TS has aliases and `any`), or changing `rust2-std`'s `std_ref` ABI.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ prioritize TypeScript first in `m1` because `moq` uses `rust2-ts` first, folding all zero-`as` TS 7.0 safety features directly into `@rust2/std` and generated TypeScript bindings across `rust2-ts`, `rust2-wasm`, `rust2-node`, and `rust2-rn`.

- **Zero-`as` rule & compile-time literal smart constructors (`@rust2/std`):**
  - Every branded or wrapped type ships runtime helpers to construct IN and convert OUT so callers never write `as`:
    - Compile-time checked literal constructors (`std.u8(42)`, `std.u16(...)`, `std.u32(...)`, `std.i8(...)`, `std.i16(...)`, `std.i32(...)`, `std.nonZeroU16(8080)`, `std.char("a")`, `std.str("hi")`) reject `0`, negative, fractional, non-finite/scientific-notation, and out-of-range numeric literals at compile time via template-literal type checks (and validate at runtime too for untyped JS callers); for `std.char`, handle both BMP 1-code-unit and astral surrogate-pair literals cleanly (`Array.from(s).length === 1` at runtime, rejecting empty strings and multi-character strings at compile time).
    - Runtime checked constructors (`std.tryU8(n)`, `std.tryNonZeroU16(n)`, `std.tryChar(s)`, `std.tryStr(s)`) return `std.Result<T, RangeError | Utf8Error>` for dynamic values.
    - Branded numeric primitives stay subtypes of `number` (`u8 extends number`) so passing them out to plain JS/DOM APIs needs no cast; wide integers ship `std.toBigInt(x)` and `std.toSafeNumber(x)` returning `std.Result`.
    - `const` type parameters (`std.array([1, 2, 3, 4])`) infer exact fixed `[T; N]` lengths without `as const`, and `NoInfer<T>` prevents accidental generic widening on secondary parameters (`unwrapOr`, `contains`, `match`).
- **Exact variance (`out` / `in out`) & zero-wrapper `&T` / `&mut T` / `T` object parameters:**
  - Define nominal `unique symbol` brands in `@rust2/std` with Rust's variance: covariant `Ref<out T>`, invariant `RefMut<in out T> extends Ref<T>`, and `Owned<T> extends RefMut<T>` (and covariant `Slice<out T>` vs invariant `SliceMut<in out T>`).
  - Owned object handles pass directly to `&T` and `&mut T` parameters (and `RefMut<T>` reborrows as `Ref<T>`) with zero wrapper allocation and no `.asRef()`/`.asMut()` call; the generated JS adapter distinguishes an owned handle (null lender node in `std_ref`) from an existing `Ref`/`RefMut` (forwarding its 4-word `std_ref`) via a single field check. Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s explicit Rust-owned `.asRef()`/`.asMut()` node for value types (`record`, `Vec`, `Bytes`, `str`) with escaping lifetimes or in-place mutation.
  - Define `ReadonlyBytes` (`Omit<Uint8Array, "set" | "fill" | "copyWithin" | "reverse" | "sort"> & { readonly [index: number]: number }`) for `&[u8]` / `Bytes` (with `std.copyBytes(b): Uint8Array` and `std.bytes(buf)` helpers) and `DeepReadonly<R>` for shared `&Record` views.
- **Rank-2 phantom lifetimes (`ScopedRef<T, S>` + `NoEscape<R, S>`) on `with*` helpers:**
  - Emit scoped `with*` helpers (running `[Symbol.dispose]()` in `finally`) for calls returning resource-holding borrows (borrowing iterators, guards with drop glue, and value-node loans).
  - Tag the callback argument with an invariant scope brand `{ readonly [SCOPE]: (s: S) => S }` and constrain the callback's return type with `NoEscape<R, S>` (recursively checking direct values, tuples/arrays, objects, `Promise`s, and returned functions/closures) so `tsc` statically rejects both returning a scoped borrow and assigning it to an outer `ScopedRef<T, symbol>` variable.
- **`asserts self is never`, typestate preservation, `Result` + generator `?`, and exhaustive `match`:**
  - Emit `asserts self is never` on synchronous module-level `void`-returning consuming `self` functions (keeping normal signatures for non-`void` and `async` consuming functions, backed by runtime `Status::Moved`), and preserve Rust phantom typestate type parameters where present.
  - Extend `@rust2/std`'s `std.Result<T, E>` (`std.ok`, `std.err`, `std.assertOk`) with generator-based `std.tryRun` / `std.tryRunAsync` (`yield*` acting as Rust's `?` with automatic union error inference) and `std.scoped` (combining `yield*` error propagation with strict LIFO `[Symbol.dispose]()` cleanup).
  - Add exhaustive `std.match(value, handlers)` for Rust tagged-union enums (compile error on missing or misspelled variants) and disambiguate colliding trait method names cleanly via `unique symbol` keys or `Trait.method(x)` module functions.
- Verify with `tsc` negative compile-fail tests (covering `NoEscape<R, S>`, invariant `S` outer-assignment rejection, literal range/zero/char rejections, `asserts self is never`, `ReadonlyBytes` mutation, `Ref<T>` mutation, `RefMut<T>` consumption, and non-exhaustive `std.match`) plus differential runtime tests in web, Node, and React Native.

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the underlying `std_ref` ABI and `@rust2/std` `Ref`/`RefMut` runtime
