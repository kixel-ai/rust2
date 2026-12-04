# [M] C# .NET 10 ref struct borrows and Roslyn analyzer, plus Go iter.Seq2 and scoped helpers

## Goal

Upgrade `rust2-ffi`'s C# bindings on `.NET 10` (C# 13/14 gated under `#if NET` while keeping Unity's C# 9 / `netstandard2.1` target compiling and passing) to use zero-GC stack-only `ref struct` values for lock-free epoch `Ref<T>`/`RefMut<T>` borrows (keeping heap `Ref` for `async`/fields/collections and heap `IDisposable` classes for guards and borrowing iterators with drop glue so value copies never double-dispose), single-signature implicit conversions from owned handles to `Ref<T>`/`RefMut<T>`, `in`/`ref readonly` large-value parameters where supported, and an embedded Roslyn analyzer in `Rust2.Std` flagging undisposed resources; and upgrade Go bindings (keeping the `go 1.24` consumer floor) to expose Go 1.23+ `iter.Seq2[Item, error]` on synchronous lazy iterators (reporting `Outlived`/`ErrClosed` errors cleanly and running `defer Close()` on `break`/`return`/`panic`) beside `Next()`/`Close()`, plus scoped `With*` borrow helpers.

Non-goals: dropping Unity IL2CPP (`UNITY_5_3_OR_NEWER`, C# 9 / `netstandard2.1`), putting disposable drop glue inside copyable C# `ref struct`s, introducing Go parameter interfaces that escape `Ref` values to the heap, dropping escaping/async `Ref<T>` support in C# or manual `Next()` stepping in Go, or requiring third-party JetBrains annotations in C# consumers.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ adopt native/scoped-first C# and Go surfaces in `m1` before `moq` locks v1 while retaining first-class `Ref`/`RefMut` for escaping/cross-`await` borrows and preserving Unity's C# 9 / `netstandard2.1` target (rejected: strictly scoped-only omitting escaping borrows; breaking Unity IL2CPP; deferring to `m2`).

- **C# (`.NET 10` C# 13/14 under `#if NET`, preserving Unity C# 9 / `netstandard2.1` in `ffi/src/csharp.rs`, `ffi/runtime/std.cs`, `Rust2.Std` NuGet):**
  - Gate C# 13/14 features under `#if NET` (just as `ffi/runtime/std.cs` already gates `UnmanagedCallersOnly` and `UInt128`), keeping a C# 9 / `netstandard2.1`-compatible generated surface for `UNITY_5_3_OR_NEWER` (`just ffi csharp unity` and the nightly Unity IL2CPP player test).
  - Under `#if NET`, emit lock-free epoch `Ref<T>` / `RefMut<T>` (plain 4-word `std_ref` values that hold no lock and have nothing to dispose) as stack-only `ref struct`s so synchronous borrows are zero-GC and cannot escape into `async` state machines or heap fields, paired with a heap `Ref` type (and explicit conversion) for `async` returns, struct/class fields, and `Vec<&T>` collections. Keep borrowing structs with drop glue (guards) and borrowing iterators as heap `IDisposable` classes on both `.NET 10` and Unity so `Dispose()` stays idempotent and value copies (`foreach`, assignment, argument passing) cannot double-free or underflow hold counts.
  - Provide single-signature owned-handle `&T`/`&mut T` parameter passing via implicit conversion operators `T -> Ref<T>`, `T -> RefMut<T>`, and `RefMut<T> -> Ref<T>` (passing a null-lender `std_ref` with zero overloads; `Ref<T>` has no conversion to `RefMut<T>`), and pass large `Copy` records/opaque values via `in` (or `ref readonly` under `#if NET`). Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.AsRef()`/`.AsMut()` rule unconditionally for all value types (`record`, `Vec`, `Bytes`, `str`, `Copy` scalars).
  - Ship a lightweight Roslyn diagnostic analyzer inside the `Rust2.Std` NuGet package (zero consumer config) that flags undisposed owned handles, borrowing guards, iterators, and value-node loans.
- **Go (`ffi/src/go.rs`, `ffi/runtime/rt.go`, keeping the `go 1.24` consumer floor):**
  - Keep concrete `Ref[T]` / `RefMut[T]` parameters (via `.AsRef()`/`.AsMut()`) so Go value `Ref`s never escape to the heap behind an interface.
  - Expose Go 1.23+ `iter.Seq2[Item, error]` on synchronous lazy iterators (100% lazy, calling `Next()` per iteration, yielding any `Outlived` or `ErrClosed` check error as the final pair matching `All(ctx)` streams and Go's error rule, and running `defer it.Close()` immediately on `break`, `return`, or `panic` without synthesizing `collect()`), preserving non-lending item lifetimes for `Ref[Item]` tied to root lenders, while keeping `Next()`/`Close()` for manual stepping and multi-iterator lockstep.
  - Add scoped `With*` helpers (`func(r Ref[T]) error`) for borrowing structs with drop glue (guards) and value-node loans so Go callers cannot forget `defer Close()`.
- Update C# and Go surface snapshots, `ffi/README.md`, and differential tests (including Unity C# 9 / `netstandard2.1` compile verification, `.NET 10` stack-scoped `ref struct` negative tests, Roslyn analyzer compile-diagnostic tests, and Go `iter.Seq2` early `break`/panic cleanup and mid-loop lender-close `ErrClosed`/`Outlived` error tests).

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI and `Ref`/`RefMut` runtime
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides lazy borrowing iterators that C# `IDisposable` enumerators and Go `iter.Seq2` wrap
