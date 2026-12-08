# [S] Add static use-after-move and aliasing &mut checks to the TypeScript lint rule

## Goal

Extend the TypeScript safety lint package from [ts-disposable-lint](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md) with intraprocedural control-flow checks that flag (a) reading or calling methods on a local binding after passing it to an `Owned<T>` consuming parameter, and (b) passing the same variable twice in one call where at least one parameter is `RefMut<T>` (`&mut` aliasing), catching the most common `Status::Moved` and `Status::Exclusive` runtime traps statically in the editor.

Non-goals: interprocedural alias analysis across arbitrary helper functions, replacing runtime `Status::Moved` / `Status::Exclusive` checks, or building a custom `tsc` compiler fork.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Include static use-after-move and `&mut` aliasing lint checks in `m1` beside `no-floating-disposable` so agent-written and human-written TypeScript callers catch ownership and borrow mistakes before runtime (rejected: deferring to `m2` or relying only on runtime status traps).

Implementation and verification:

- Add two focused rules (or checks within the existing lint package):
  - `no-use-after-move`: track local bindings passed into a parameter typed as `Owned<T>` (not `Ref<T>` or `RefMut<T>`) across straight-line statements and branches; flag any subsequent read, method call, or argument pass before reassignment, while allowing clean branch-only moves and rebinding.
  - `no-aliased-mut-borrow`: flag call expressions where the same identifier or simple member path appears in two argument positions and at least one parameter is typed `RefMut<T>` or `Owned<T>` (including receiver + argument, such as `Foo.combine(x, x)` with `RefMut` or `Track.replace(x, x)` with `Owned` + `Ref`/`RefMut`, which would otherwise trap at runtime with `Status::Moved` or `Status::Exclusive`).
- Add positive and negative fixtures covering control-flow merges, loops, rebinding, `Owned<T>` returns/stores, `Ref<T>` + `Ref<T>` (allowed), `RefMut<T>` + `Ref<T>` (flagged), `RefMut<T>` + `RefMut<T>` (flagged), `Owned<T>` + `Ref<T>` (flagged), and `Owned<T>` + `RefMut<T>` (flagged), and enable both checks on `rust2`'s own TypeScript test suites.

## Required

- [Ship a no-floating-disposable lint rule](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md) - provides the TypeScript lint package and `Owned<T>` / `RefMut<T>` type inspection harness
