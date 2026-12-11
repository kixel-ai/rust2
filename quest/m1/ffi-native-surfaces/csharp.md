# [M] C# .NET 10 ref struct borrows, implicit owned-handle conversions, and Unity C# 9 parity

## Goal

Wire `Ref<T>` and `RefMut<T>` directly into `rust2-cs` on `.NET 10` (C# 13/14 gated under `#if NET`, keeping Unity's C# 9 / `netstandard2.1` target compiling and passing) using zero-GC stack-only `ref struct` values for lock-free epoch borrows, heap `Ref` for `async`/fields/collections, heap `IDisposable` classes for guards and borrowing iterators with drop glue, single-signature implicit owned-handle conversions, and `in`/`ref readonly` large-value parameters.

Non-goals: dropping Unity IL2CPP (`UNITY_5_3_OR_NEWER`, C# 9 / `netstandard2.1`), putting disposable drop glue inside copyable `ref struct`s, shipping the Roslyn analyzer (tracked in [csharp-roslyn-analyzer](/quest/m1/ffi-native-surfaces/csharp-roslyn-analyzer.md)), or requiring JetBrains annotations.

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ land C# `Ref<T>`/`RefMut<T>` directly with `.NET 10` `ref struct` borrows and implicit owned-handle conversions in the split `rust2-cs` crate while preserving Unity C# 9, splitting Go and the Roslyn analyzer into separate quests (rejected: landing throwaway strict `.AsRef()` on owned handles first; breaking Unity IL2CPP; bundling with Go and Roslyn).

- Gate C# 13/14 features under `#if NET` (matching `ffi/runtime/std.cs`'s existing `UnmanagedCallersOnly`/`UInt128` gates), keeping C# 9 / `netstandard2.1` passing (`just ffi csharp unity` and nightly Unity IL2CPP). Add `-define:NET` to generated-source compilation flags for `.NET` targets in `ffi/justfile` and `ffi/tests/fixtures.rs` so Roslyn `.NET` checks compile and test the `#if NET` surface.
- Wire `Ref<T>` and `RefMut<T>` over `std_ref` (migrating C# off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy):
  - Under `#if NET`, emit lock-free epoch `Ref<T>` / `RefMut<T>` as stack-only `ref struct`s paired with a heap `Ref` type (and explicit conversion) for `async` returns, fields, and `Vec<&T>` collections. Keep borrowing structs with drop glue (guards) and borrowing iterators as heap `IDisposable` classes on both `.NET 10` and Unity so `Dispose()` stays idempotent and value copies cannot double-free or underflow hold counts.
  - Provide single-signature owned-handle `&T`/`&mut T` parameter passing via implicit conversion operators `T -> Ref<T>`, `T -> RefMut<T>`, and `RefMut<T> -> Ref<T>` (zero overloads; `Ref<T>` has no conversion to `RefMut<T>`).
  - Never lower stored `T -> Ref<T>` / `T -> RefMut<T>` conversions to a null-lender `std_ref`: create the borrow through the `rust2-std` runtime to capture the node's current loan state and epoch alongside any retained managed owner reference. Likewise, for `RefMut<T> -> Ref<T>`, create a shared reborrow through the runtime (capturing the node's current loan state/epoch rather than forwarding `RefMut<T>`'s node generation, which survives mutation), so `Ref<Foo> r = owner; owner.Dispose(); use(r);` and `owner -> RefMut<Foo> -> Ref<Foo>` mutation invalidation both fail cleanly with `Outlived`.
  - Pass large `Copy` records/opaque values via `in` (or `ref readonly` under `#if NET`), and keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.AsRef()` for all shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`) and `.AsMut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md).
- Update C# surface snapshots, `ffi/README.md`, and differential/compile-fail tests covering Unity C# 9 / `netstandard2.1`, `.NET 10` `#if NET` stack-scoped `ref struct` negative tests, disposal `Outlived`, and reborrow mutation-invalidation `Outlived`.

## Required

- [Core std_ref ABI and C references](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI, extractor region rules, and C runtime
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides lazy borrowing iterators wrapped by C# `IDisposable` enumerators
- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides the standalone `rust2-cs` crate
