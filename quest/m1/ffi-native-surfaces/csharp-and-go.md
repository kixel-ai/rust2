# [M] C# 13 ref struct borrows and Roslyn analyzer, plus Go 1.27 iter.Seq and scoped helpers

## Goal

Upgrade `rust2-ffi`'s C# 13 (.NET 10) bindings to use zero-GC stack-only `ref struct` borrows and lazy iterators for synchronous paths (keeping heap `IDisposable` `Ref<T>`/`RefMut<T>` for `async`/fields/collections), `in`/`ref` owned-handle and large-value parameters, and an embedded Roslyn analyzer in `Rust2.Std` flagging undisposed resources; and upgrade Go 1.27 bindings to expose Go 1.23+ `iter.Seq[Item]` on synchronous lazy iterators (with automatic `defer Close()` on `break`/`return`/`panic`) beside `Next()`/`Close()`, plus scoped `With*` borrow helpers.

Non-goals: dropping escaping/async `Ref<T>` support in C# or manual `Next()` stepping in Go, or requiring third-party JetBrains annotations in C# consumers.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ adopt native/scoped-first C# 13 and Go 1.27 surfaces in `m1` before `moq` locks v1 while retaining first-class `Ref`/`RefMut` where escaping or cross-`await` borrows are needed (rejected: strictly scoped-only omitting escaping borrows; deferring to `m2`).

- **C# 13 / .NET 10 (`ffi/src/csharp.rs`, `ffi/runtime/rt.cs`, `Rust2.Std` NuGet):**
  - Use C# 13 `ref struct` (implementing `IDisposable` for `using var`, usable with `allows ref struct` and duck-typed `foreach`) for synchronous `Ref<T>` / `RefMut<T>` returns and synchronous lazy iterators so sync borrows and iteration are stack-bound and zero-GC, while keeping heap `IDisposable` `Ref<T>` / `RefMut<T>` (and an explicit conversion when needed) for `async` returns, struct/class fields, and `Vec<&T>` collections.
  - Pass owned object handles directly into `&T`/`&mut T` parameters (zero wrapper, passing null-lender `std_ref`) and pass large `Copy` records/opaque values via `in` / `ref readonly`, keeping [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s explicit `.AsRef()`/`.AsMut()` node for value types with escaping lifetimes or in-place mutation.
  - Ship a lightweight Roslyn diagnostic analyzer inside the `Rust2.Std` NuGet package (zero consumer config) that flags undisposed owned handles, borrowing guards, and value-node loans.
- **Go 1.27 (`ffi/src/go.rs`, `ffi/runtime/rt.go`):**
  - Expose Go 1.23+ `iter.Seq[Item]` on synchronous lazy iterators (100% lazy, calling `Next()` per iteration and running `defer it.Close()` immediately on `break`, `return`, or `panic` without synthesizing `collect()`), preserving non-lending item lifetimes for `Ref[Item]` tied to root lenders, while keeping `Next()`/`Close()` for manual stepping and multi-iterator lockstep.
  - Add scoped `With*` helpers (`func(r Ref[T])`) for borrowing structs with drop glue (guards) and value-node loans so Go callers cannot forget `defer Close()`.
- Update C# and Go surface snapshots, `ffi/README.md`, and differential tests (including early `break`/panic cleanup for `iter.Seq`, stack-scoped `foreach` in C#, and Roslyn analyzer compile-diagnostic tests).

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI and `Ref`/`RefMut` runtime
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides lazy borrowing iterators that C# `ref struct` enumerators and Go `iter.Seq` wrap
