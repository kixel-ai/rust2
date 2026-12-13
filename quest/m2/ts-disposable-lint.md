# [M] Ship TypeScript safety lint rules (no-floating-disposable, no-use-after-move, no-aliased-mut-borrow)

## Goal

Ship a single lightweight TypeScript safety lint package (for `oxlint` / `typescript-eslint`, usable in `moq` and `rust2`'s own TypeScript checks) with three type-aware rules over `@rust2/std`'s `Owned<T>`, `Ref<T>`, `RefMut<T>`, `Disposable`, `std.Call<T>`, and `std.Result<T, E>` types:
1. `no-floating-disposable`: catches forgotten `using` / disposal on any `Disposable` / `AsyncDisposable` handle, guard, borrowing iterator, or value-node loan (including awaited `std.Call<T>` results and disposable payloads inside either branch of `std.Result<T, E>`).
2. `no-use-after-move`: catches reading, calling, or passing a local binding after passing it to an `Owned<T>` consuming parameter or `.close()` / `[Symbol.dispose]()` in straight-line or dominating control flow.
3. `no-aliased-mut-borrow`: catches passing the same identifier twice to a single call when at least one parameter takes `RefMut<T>` (such as `foo(x, x)` where one slot is `&mut T`).

Non-goals: building a full custom TypeScript compiler plugin, whole-program alias analysis, or replacing runtime `Status::Moved` / `FinalizationRegistry` / epoch checks.

## Plan

Decided 2026-12-04, 2026-12-07, and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ merge `m1/web/ts-move-alias-lint.md` into this quest so all three `@rust2/std` lint rules ship in one package over one type-inspection harness without duplicating setup across two PRs (rejected: two separate `[S]` quests over the same lint package; relying solely on `tsc` or docs).

- **`no-floating-disposable`:** inspect call expressions, `await` expressions (such as `const b = await Channel.recv(channel)` returning `std.Call<std.Bytes>`), and `std.Result<T, E>` values where either `ok` (`T`) or `error` (`E`) is disposable. Flag any discarded or non-`using` local disposable unless handled by:
  - `using` / `await using` (including unwrap-then-`using` on either branch of `std.Result`),
  - returning the value to the caller,
  - passing directly into a consuming `Owned<T>` parameter, `scope.own(...)` (`std.scoped`), or `DisposableStack` / `AsyncDisposableStack` (`use` / `adopt`),
  - storing into an object/class field (`this.#session = ...`) or an owning collection (`Map`, `Set`, array), or
  - explicit disposal via `[Symbol.dispose]()` / `[Symbol.asyncDispose]()` / `.close()` in a `try`/`finally`.
- **`no-use-after-move`:** track local identifiers passed to any parameter typed `Owned<T>` (distinguished from `Ref<T>` and `RefMut<T>` via `@rust2/std`'s nominal brand) or explicitly closed/disposed; flag any subsequent use in dominating control flow unless reassigned first (respecting conditional branches, loops, and `try`/`catch` conservatively to avoid false positives).
- **`no-aliased-mut-borrow`:** flag any call expression passing the same identifier (or identical member path `a.b` without intervening mutation) to two arguments where at least one parameter is typed `RefMut<T>` or `Owned<T>`.
- Target `oxlint` (JS plugin / type-aware rule if supported at the pinned version, else `typescript-eslint`) with zero runtime cost, enable on `rust2`'s own TypeScript test suites, and test positive and negative fixtures for all three rules.

## Required

- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s `Owned<T>`, `Ref<T>`, `RefMut<T>`, `Disposable`, and `std.Result` brands the rules inspect
- [TypeScript ergonomics](/quest/m2/ffi-ergonomics/ts-ergonomics.md) - defines `std.scoped` / `std.scopedAsync` handled by `no-floating-disposable`
