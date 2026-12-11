# [S] Ship Roslyn disposal analyzer inside Rust2.Std NuGet package

## Goal

Ship a lightweight Roslyn diagnostic analyzer embedded inside the `Rust2.Std` NuGet package (zero consumer configuration) that flags undisposed owned handles, borrowing guards, borrowing iterators, and value-node loans in C# callers.

Non-goals: requiring third-party JetBrains annotations or changing the C# runtime ABI.

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ ship an embedded Roslyn disposal analyzer in `Rust2.Std` in `m1`, split into its own `[S]` quest behind [C# native surfaces](/quest/m1/ffi-native-surfaces/csharp.md) so the analyzer package wiring does not bloat the C# generator PR.

- Build and bundle a Roslyn `DiagnosticAnalyzer` inside `Rust2.Std`'s NuGet package (`analyzers/dotnet/cs/`) with zero consumer config.
- Flag undisposed local values of `IDisposable` owned handles, borrowing guards, borrowing iterators, and value-node loans unless disposed via `using`, returned, stored in an owning field/collection, or passed to a consuming parameter.
- Add Roslyn analyzer compile-diagnostic tests covering both positive (missing `using`) and negative (`using`, return, field store, consuming call) cases.

## Required

- [C# .NET 10 ref struct borrows](/quest/m1/ffi-native-surfaces/csharp.md) - settles the C# `IDisposable` handle, guard, iterator, and `Ref` types the analyzer inspects
