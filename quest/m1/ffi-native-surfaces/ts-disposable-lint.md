# [S] Ship a no-floating-disposable lint rule for TypeScript callers

## Goal

Ship a lightweight `no-floating-disposable` lint rule (for `oxlint` / ESLint, usable in `moq` and `rust2`'s own TypeScript checks) that catches forgotten `using` / disposal on any `Disposable` / `AsyncDisposable` handle, guard, borrowing iterator, or value-node loan returned by `@rust2/std`, `rust2-ts`, or `rust2-ffi` TypeScript bindings, closing the one resource-management gap that `tsc` itself cannot enforce.

Non-goals: building a full custom TypeScript compiler plugin or replacing runtime `FinalizationRegistry` / epoch safety nets.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ include a lightweight `no-floating-disposable` lint rule in `m1` beside [ts.md](/quest/m1/ffi-native-surfaces/ts.md) so agent-written TypeScript callers cannot silently drop handles or guards via plain `const x = ...` instead of `using x = ...` (rejected: relying solely on `tsc` or docs).

- Flag any call expression whose return type implements `Disposable` or `AsyncDisposable` (or `@rust2/std`'s `Owned<T>` / resource-holding borrow types) unless the value is:
  - bound with `using` or `await using`,
  - returned to the caller,
  - passed directly into a consuming `Owned<T>` parameter or `scope.own(...)` (from `std.scoped`), or
  - explicitly disposed via `[Symbol.dispose]()` / `.close()` in a `try`/`finally` block.
- Target `oxlint` (JS plugin / custom rule if supported at the pinned version, or type-aware ESLint / `typescript-eslint` rule) with zero extra runtime cost, test it on both positive (forgotten `using` / discarded return) and negative (`using`, `scope.own`, returned handle, consuming call) fixtures, and enable it on `rust2`'s own TypeScript test suites.

## Required

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s `Owned<T>`, `Disposable`, and `std.scoped` surface the rule checks
