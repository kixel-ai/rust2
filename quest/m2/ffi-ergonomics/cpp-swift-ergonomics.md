# [S] C++23 rs::result monadic/std::expected interop and Swift 6 sync typed throws

## Goal

Add the additive C++23 and Swift 6 error-handling ergonomics deferred from `m1`: C++23 monadic combinators (`.and_then`, `.transform`, `.or_else`, `.transform_error`) plus checked `std::expected<T, E>` interop on `rs::result<T, E>`, and Swift 6.0+ concrete sync typed throws (`throws(E)`, `throws(CheckError)`, `throws(CallError<E>)`) on synchronous exports while keeping untyped `async throws` for cancellable async exports.

Non-goals: replacing `rs::result`'s `detail::fail`-checked `value()`/`operator*`/`error()` with unchecked `std::expected::operator*`, enabling Swift's experimental `Lifetimes` flags (tracked in [swift-bytes-span](/quest/m3/swift-bytes-span.md)), or changing `rust2-std`'s `std_ref` ABI.

## Plan

Split from [ffi-native-surfaces/cpp23.md](/quest/m1/ffi-native-surfaces/cpp23.md) and [ffi-native-surfaces/swift64.md](/quest/m1/ffi-native-surfaces/swift64.md) on 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land core C++23/Swift `std_ref` migration in `m1` first to unblock `remove-legacy-lender`, and land C++23 monadic/`std::expected` helpers and Swift sync typed throws here in `m2` (note: Swift sync typed throws changes `throws` to `throws(CallError<E>)` where `CheckError` is also possible, so it lands before [verify-first-release-cut](/quest/m3/verify-first-release-cut.md) or batches into the next breaking release per [AGENTS.md](/AGENTS.md)).

- **C++23 (`rust2-cpp` + `std.hpp`):**
  - Keep `rs::result<T, E>`'s `[[nodiscard]]` and `detail::fail`-checked `value()`, `operator*`, and `error()`.
  - Add C++23 monadic combinators (`.and_then`, `.transform`, `.or_else`, `.transform_error`) plus explicit checked conversion to and from `std::expected<T, E>` (handling `void` and `-fno-exceptions`).
- **Swift 6 (`rust2-swift`):**
  - Keep the macOS 13 / iOS 16 deployment floor and zero experimental flags.
  - Adopt Swift 6.0+ concrete typed throws on synchronous exports only: classify each sync export accounting for both handle status and target availability (`#[cfg]`-unavailable items can throw `CheckError` even without a handle), emitting `throws(E)` only when no `CheckError` path exists, `throws(CheckError)` for infallible functions with a handle or target-availability check, and `enum CallError<E: Error>: Error { case check(CheckError); case err(E) }` (`throws(CallError<E>)`) when both can occur, keeping `Copyable` box wrapping for non-`Copyable` Rust error objects so `Error: Copyable` holds.
  - Keep untyped `async throws` on cancellable async exports so `CancellationError` propagates unchanged.
- Update C++ and Swift surface snapshots, `ffi/README.md`, and differential/compile-fail tests (including `-fno-exceptions` C++ tests and Swift cancellation + target-unavailable tests).

## Required

- [C++23 floor, Ref/RefMut, and implicit owned-handle borrows](/quest/m1/ffi-native-surfaces/cpp23.md) - establishes the C++23 floor and `rs::ref`/`rs::ref_mut` surface in `rust2-cpp`
- [Swift 6.4 Ref/RefMut and ~Copyable borrow protocols](/quest/m1/ffi-native-surfaces/swift64.md) - establishes the Swift `Ref`/`RefMut` and `~Copyable` protocol surface in `rust2-swift`
