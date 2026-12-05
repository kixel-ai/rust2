# [S] Ship a no-floating-disposable lint rule for TypeScript callers

## Goal

Ship a lightweight `no-floating-disposable` lint rule (for `oxlint` / ESLint, usable in `moq` and `rust2`'s own TypeScript checks) that catches forgotten `using` / disposal on any `Disposable` / `AsyncDisposable` handle, guard, borrowing iterator, or value-node loan returned by `@rust2/std`, `rust2-ts`, or `rust2-ffi` TypeScript bindings (including awaited `std.Call<T>` results and disposable payloads inside `std.Result<T, E>`), closing the resource-management gap that `tsc` itself cannot enforce without flagging valid ownership transfers into fields, collections, or `DisposableStack`.

Non-goals: building a full custom TypeScript compiler plugin or replacing runtime `FinalizationRegistry` / epoch safety nets.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ include a lightweight `no-floating-disposable` lint rule in `m1` beside [ts.md](/quest/m1/ffi-native-surfaces/ts.md) so agent-written TypeScript callers cannot silently drop handles or guards via plain `const x = ...` instead of `using x = ...` (rejected: relying solely on `tsc` or docs).

- Inspect call expressions, `await` expressions (such as `const b = await Channel.recv(channel)` where the call returns `std.Call<std.Bytes>` and the awaited value is disposable), and `std.Result<T, E>` values where **either** the `ok` payload `T` or the `error` payload `E` is disposable (such as `TrackProducer.appendFrame(...)`, `DatagramProducer.write(...)` returning `std.Result<undefined, Error_>`, and `CatalogSections.set(...)` returning a disposable error). Flag any discarded or non-`using` local disposable value unless ownership is properly handled by:
  - binding with `using` or `await using` (including the unwrap-then-`using` pattern on either branch of `std.Result`),
  - returning the value to the caller,
  - passing it directly into a consuming `Owned<T>` parameter, `scope.own(...)` (from `std.scoped`), or `DisposableStack` / `AsyncDisposableStack` (`use` / `adopt`),
  - storing it into an object/class property or field (`this.#session = ...`) or a collection (`Map`, `Set`, array) managed by an owning container, or
  - explicitly disposing it via `[Symbol.dispose]()` / `[Symbol.asyncDispose]()` / `.close()` in a `try`/`finally` block.
- Target `oxlint` (JS plugin / custom rule if supported at the pinned version, or type-aware ESLint / `typescript-eslint` rule) with zero extra runtime cost, test it on both positive fixtures (forgotten `using`, discarded return, `const b = await Channel.recv(...)`, discarded `std.Result<Disposable, E>`, discarded `std.Result<undefined, DisposableError>`) and negative fixtures (`using`, `await using`, unwrap-then-`using` on both `ok` and `error` branches of `std.Result`, `scope.own`, `DisposableStack.use`/`adopt`, field/property/collection stores, returned handle, consuming call), and enable it on `rust2`'s own TypeScript test suites. Optionally evaluate adding a follow-up use-after-consume check if static flagging of repeated consuming module calls is needed.

## Required

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s `Owned<T>`, `Disposable`, `std.Result`, and `std.scoped` surface the rule checks
