# [M] Swift 6.4 Ref/RefMut, ~Copyable borrow protocols, and sync typed throws

## Goal

Wire `Ref<T>` and `RefMut<T>` into `rust2-swift` directly with Swift 6.4 single-signature `~Copyable` borrow protocols (so owned `~Copyable` handles pass directly to `&T`/`&mut T` parameters with zero overloads and zero wrapper allocation) and Swift 6.0+ concrete typed throws (`throws(E)`, `throws(CheckError)`, `throws(CallError<E>)`) on synchronous exports, keeping untyped `async throws` for cancellable async exports and zero experimental compiler flags.

Non-goals: enabling Swift's experimental `-enable-experimental-feature Lifetimes` flag (tracked in [swift-bytes-span](/quest/m3/swift-bytes-span.md)), dropping the macOS 13 / iOS 16 deployment floor, or changing `rust2-std`'s `std_ref` C ABI.

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ land Swift `Ref<T>`/`RefMut<T>`, `~Copyable` borrow protocols, and sync concrete typed throws directly in the split `rust2-swift` crate in `m1` before `moq` locks v1, skipping throwaway strict `.asRef()`/`.asMut()` on owned handles (rejected: enabling experimental `Lifetimes` flags; landing throwaway `.asRef()` first; bundling with C++23).

- Keep the macOS 13 / iOS 16 deployment floor and zero experimental flags.
- Wire `Ref<T>` and `RefMut<T>` over `std_ref` (migrating Swift off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy):
  - Emit `~Copyable` capability protocols (`public protocol FooRef: ~Copyable`, `public protocol FooRefMut: FooRef, ~Copyable`) conformed to by owned `Foo` (both `~Copyable` structs and `Copyable` error classes), `Ref<Foo>`, and `RefMut<Foo>`, so every `&T` / `&mut T` parameter uses one generic signature (`borrowing T` where `T: FooRef & ~Copyable`, or `inout T` where `T: FooRefMut & ~Copyable`) with zero overloads and zero wrapper allocation.
  - Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.asRef()` for all shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`) and `.asMut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md), and keep `Ref<T>`/`RefMut<T>` for borrowed returns until [swift-bytes-span](/quest/m3/swift-bytes-span.md) lands stable `Lifetimes`.
- Adopt Swift 6.0+ concrete typed throws on synchronous exports only: classify each sync export accounting for both handle status and target availability (`#[cfg]`-unavailable items can throw `CheckError` even without a handle), emitting `throws(E)` only when no `CheckError` path exists, `throws(CheckError)` for infallible functions with a handle or target-availability check, and `enum CallError<E: Error>: Error { case check(CheckError); case err(E) }` (`throws(CallError<E>)`) when both can occur, keeping `Copyable` box wrapping for non-`Copyable` Rust error objects so `Error: Copyable` holds. Keep untyped `async throws` on cancellable async exports so `CancellationError` propagates unchanged.
- Update Swift surface snapshots, `ffi/README.md`, and differential/compile-fail tests (including cancellation and target-unavailable tests).

## Required

- [Core std_ref ABI and C references](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI, extractor region rules, and C runtime
- [Split C-ABI backends into stable rust2-cpp, rust2-swift, and rust2-go](/quest/m1/ffi-split/cpp-swift-go.md) - provides the standalone `rust2-swift` crate
