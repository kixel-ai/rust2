# [M] TypeScript ergonomics: Rank-2 ScopedRef, literal smart constructors, Result/?, scopedAsync, and std.match

## Goal

Extend `@rust2/std` and generated TypeScript bindings (`rust2-js`, `rust2-wasm`, plus the shared boundary contract used by [ts-simplify](/quest/m4/ts-simplify/README.md), and native `rust2-node` where compatible with its native Node-API surface from [node-native-api](/quest/m1/ffi-split/node-native-api.md)) with Rank-2 escape-preventing `ScopedRef<T, S>` + `NoEscape<R, S>` on `with*` helpers, compile-time literal smart constructors alongside runtime `try*` constructors, generator-based `std.tryRun` / `std.tryRunAsync` / `std.scoped` / `std.scopedAsync` (`yield*` as `?` with LIFO `[Symbol.dispose]` / `[Symbol.asyncDispose]` cleanup), exhaustive `std.match`, `const` type parameters, `NoInfer<T>`, and collision-free trait disambiguation.

Non-goals: duplicating the core `Ref`/`RefMut`/`Owned` + `ReadonlyBytes` `std_ref` migration in [ffi-native-surfaces/ts.md](/quest/m1/ffi-native-surfaces/ts.md), relying on `using` alone for drop safety (covered by [ts-disposable-lint](/quest/m2/ts-disposable-lint.md)), or requiring mandatory branded wrappers on ordinary narrow integers.

## Plan

Split from [ffi-native-surfaces/ts.md](/quest/m1/ffi-native-surfaces/ts.md) and [ts-platform-ergonomics.md](/quest/m1/web/ts-platform-ergonomics.md) on 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land core `std_ref` / `Owned <: RefMut <: Ref` / `ReadonlyBytes` in `m1` first to unblock `remove-legacy-lender`, and ship additive TypeScript ergonomics sugar here in `m2`.

- **Zero-`as` compile-time literal smart constructors (`@rust2/std`):**
  - Keep check-once's rule ([kixel-ai/rust2#1624](https://github.com/kixel-ai/rust2/pull/1624)) that narrow integer brands (`Num<T>`) stay optional on parameters while `NonZero<T>`, `char`, and `std.Str` stay checked once at conversion, and add zero-`as` constructors:
    - Compile-time checked literal constructors (`std.u8(42)`, `std.u16(...)`, `std.u32(...)`, `std.i8(...)`, `std.i16(...)`, `std.i32(...)`, `std.nonZeroU16(8080)`, `std.str("hi")`, `std.char("a")`): check integrality and per-type bounds (allowing `0` on ordinary integers, rejecting `0` only on `NonZero*`, rejecting fractional/non-finite/out-of-range literals, validating single Unicode scalar without lone UTF-16 surrogates for `std.char`, and validating at runtime too for untyped JS callers).
    - Runtime checked constructors (`std.tryU8(n)`, `std.tryNonZeroU16(n)`, `std.tryChar(s)`, `std.tryStr(s)`) returning `std.Result<T, RangeError | Utf8Error>`.
    - Wide integer helpers `std.toBigInt(x)` and `std.toSafeNumber(x)` returning `std.Result`; `const` type parameters (`std.array([1, 2, 3, 4])`) inferring fixed `[T; N]` lengths without `as const`; `NoInfer<T>` preventing accidental generic widening on secondary parameters (`unwrapOr`, `contains`, `match`).
- **Rank-2 phantom lifetimes (`ScopedRef<T, S>` + `NoEscape<R, S>`) on `with*` helpers:**
  - Emit scoped `with*` helpers (running `[Symbol.dispose]()` in `finally`) for calls returning resource-holding borrows (borrowing iterators, guards with drop glue, and value-node loans).
  - Tag the callback argument with an invariant scope brand `{ readonly [SCOPE]: (s: S) => S }` and constrain the callback's return type with `NoEscape<R, S>` (recursively checking direct values, tuples/arrays, objects, `Promise`s, and function types whose signatures expose `S`) so `tsc` statically rejects returning any value whose type exposes `S` and rejects assigning `ScopedRef<T, S>` to an outer `ScopedRef<T, symbol>` variable. Always invalidate the loan at scope exit and check validity at runtime for closures whose inferred type hides `S`.
- **`Result` + generator `?`, `std.scoped` / `std.scopedAsync`, `std.match`, and trait disambiguation:**
  - Extend `@rust2/std`'s `std.Result<T, E>` with `std.assertOk`, generator-based `std.tryRun` / `std.tryRunAsync` (`yield*` acting as Rust's `?` with automatic union error inference), `std.scoped` (combining `yield*` error propagation with strict LIFO `[Symbol.dispose]()` cleanup), and `std.scopedAsync` (`Symbol.asyncDispose` / `await using` with `SuppressedError`, keeping Rust `Drop` strictly on `Symbol.dispose`).
  - Add exhaustive `std.match(value, handlers)` for Rust tagged-union enums and disambiguate colliding trait method names via `unique symbol` keys or `Trait.method(x)` module functions.
- Verify with `tsc` negative compile-fail tests (`NoEscape<R, S>` escapes, invariant `S` outer-assignment rejection, literal range/zero/lone-surrogate `std.char` rejections, and non-exhaustive `std.match`) plus differential runtime tests in web and Node.

## Required

- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s core `Owned<T>`, `Ref<T>`, `RefMut<T>`, `ReadonlyBytes`, and `std.Result` surface this extends
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides borrowing iterators wrapped by TypeScript `with*` helpers
