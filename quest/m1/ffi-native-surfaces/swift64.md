# [M] Swift 6.4 Ref/RefMut and ~Copyable borrow protocols

## Goal

Wire `Ref<T>` and `RefMut<T>` into `rust2-swift` directly with Swift 6.4 single-signature `~Copyable` borrow protocols (migrating off legacy `Object::lent`/`Lender` so owned `~Copyable` handles pass directly to `&T`/`&mut T` parameters with zero overloads and zero wrapper allocation), keeping zero experimental compiler flags.

Non-goals: Swift 6.0+ concrete sync typed throws (split to [cpp-swift-ergonomics](/quest/m2/ffi-ergonomics/cpp-swift-ergonomics.md)), enabling Swift's experimental `-enable-experimental-feature Lifetimes` flag (tracked in [swift-bytes-span](/quest/m3/swift-bytes-span.md)), dropping the macOS 13 / iOS 16 deployment floor, or changing `rust2-std`'s `std_ref` C ABI.

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land Swift `Ref<T>`/`RefMut<T>` and `~Copyable` borrow protocols directly in the split `rust2-swift` crate in `m1` to unblock `remove-legacy-lender`, moving sync concrete typed throws to [cpp-swift-ergonomics](/quest/m2/ffi-ergonomics/cpp-swift-ergonomics.md) (rejected: enabling experimental `Lifetimes` flags; landing throwaway `.asRef()` first; bundling with C++23).

- Keep the macOS 13 / iOS 16 deployment floor and zero experimental flags.
- Wire `Ref<T>` and `RefMut<T>` over `std_ref` (migrating Swift off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy):
  - Emit `~Copyable` capability protocols (`public protocol FooRef: ~Copyable`, `public protocol FooRefMut: FooRef, ~Copyable`) conformed to by owned `Foo` (both `~Copyable` structs and `Copyable` error classes), `Ref<Foo>`, and `RefMut<Foo>`, so every `&T` / `&mut T` parameter uses one generic signature (`borrowing T` where `T: FooRef & ~Copyable`, or `inout T` where `T: FooRefMut & ~Copyable`) with zero overloads and zero wrapper allocation.
  - Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.asRef()` for all shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`) and `.asMut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md), and keep `Ref<T>`/`RefMut<T>` for borrowed returns until [swift-bytes-span](/quest/m3/swift-bytes-span.md) lands stable `Lifetimes`.
- Update Swift surface snapshots, `ffi/README.md`, and differential/compile-fail tests.

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value-node `.as_ref()`/`.as_mut()` runtime its shared value parameters take
- [reserve-commit](/quest/m1/ffi-refs/reserve-commit.md) - provides the consuming conversion of a value holding handles
- [non-send](/quest/m1/ffi-refs/non-send.md) - gives a borrow of a non-`Send` object a `std_ref` form, so its legacy lent handle has none left to keep
- [tuples-results-futures](/quest/m1/ffi-refs/tuples-results-futures.md) - gives tuple, `Result`-error, and future borrows a `std_ref` form, so their legacy forms have none left to keep
- [Split C-ABI backends into stable rust2-cpp, rust2-swift, and rust2-go](/quest/m1/ffi-split/cpp-swift-go.md) - provides the standalone `rust2-swift` crate
