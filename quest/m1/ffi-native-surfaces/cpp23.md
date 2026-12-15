# [M] C++23 floor, Ref/RefMut, and implicit owned-handle borrows

## Goal

Drop C++17 and C++20 support from `rust2-cpp` and its package metadata in favor of a C++23 consumer floor, wire `rs::ref<T>` and `rs::ref_mut<T>` directly with single-signature implicit owned-handle conversions (migrating off legacy `Object::lent`/`Lender` and skipping throwaway strict `.as_ref()`/`.as_mut()` on owned handles), and add `lifetimebound` annotations.

Non-goals: C++23 `rs::result` monadic combinators and `std::expected<T, E>` interop (split to [cpp-swift-ergonomics](/quest/m2/ffi-ergonomics/cpp-swift-ergonomics.md)), bumping C11 past its existing floor, replacing `rs::result`'s checked accessors with unchecked `std::expected::operator*`, or changing `rust2-std`'s `std_ref` C ABI.

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land C++23 floor and `rs::ref<T>`/`rs::ref_mut<T>` directly in the split `rust2-cpp` crate with single-signature implicit owned-handle conversions, moving additive `rs::result` monadic combinators and `std::expected` interop to [cpp-swift-ergonomics](/quest/m2/ffi-ergonomics/cpp-swift-ergonomics.md) (rejected: keeping C++17/C++20 `#ifdef` fallbacks; landing throwaway `.as_ref()` on owned handles first; bundling with Swift).

- Drop C++17 and C++20 support and propagate the C++23 consumer floor across `rust2-cpp`, `std.hpp`, `ffi/README.md`, `xtask/src/ffi/native.rs`, `xtask/src/bench/ffi.rs`, `ffi/tests/fixtures.rs`, CMake `cxx_std_23` (exported targets and shared `rust2-std` header package), and the direct pkg-config `-std=c++23` smoke compile. Preserve `-fno-exceptions -fno-rtti` support and keep the C11 floor untouched.
- Delete all C++17/C++20 `#if __cplusplus` fallback guards and use `std::span`, `<=>`, `co_await` coroutines, and `std::ranges` unconditionally. Keep `rs::result<T, E>`'s existing `[[nodiscard]]` and `detail::fail`-checked accessors untouched here.
- Wire `rs::ref<T>` and `rs::ref_mut<T>` over `std_ref` (migrating C++ off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `rs::ref` with explicit copy):
  - Accept owned object handles directly in single-signature `rs::ref<T>` (`&T`) and `rs::ref_mut<T>` (`&mut T`) parameters via non-explicit converting constructors `rs::ref<T>(const T&)` and `rs::ref_mut<T>(T&)`, plus reborrow `rs::ref<T>(rs::ref_mut<T>)`.
  - Delete rvalue overloads (`ref(const T&&) = delete;` and `ref_mut(T&&) = delete;`) so temporary owners fail to compile on GCC, Clang, and MSVC alike.
  - Capture an epoch-checked lender node from the owned handle in storable conversions (`rs::ref<T>(const T&)` and `rs::ref_mut<T>(T&)`), never a null-lender `std_ref`; for `rs::ref<T>(rs::ref_mut<T>)`, create a shared reborrow through the `rust2-std` runtime (capturing the node's current loan state/epoch rather than forwarding the `RefMut`'s node generation, which survives mutation) so mutating through the parent `rs::ref_mut<T>` invalidates the stored `rs::ref<T>` with `Outlived`. Reserve null-lender `std_ref` strictly for call-scoped receiver calls where the caller keeps the owner alive for the call's duration.
  - Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.as_ref()` for escaping shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`; non-escaping sync `&T` value parameters follow the outcome of [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md)) and `.as_mut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md).
- Guard `[[clang::lifetimebound]]` / `[[msvc::lifetimebound]]` via `__has_cpp_attribute(...)` so Clang and MSVC diagnose dangling borrows while GCC, Clang, and MSVC all pass `-Wall -Wextra -Werror`.
- Update C++ surface snapshots, `ffi/README.md`, `ffi/release/README.md`, and differential/compile-fail tests (including rvalue-owner rejection on GCC/Clang/MSVC and `Outlived` on stored `rs::ref<Foo>` after destroying its lvalue owner).

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value-node `.as_ref()`/`.as_mut()` runtime its shared value parameters take
- [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md) - settles whether non-escaping sync `&T` value parameters use call-scoped views or value-node `.as_ref()` before C++ locks its surface
- [reserve-commit](/quest/m1/ffi-refs/reserve-commit.md) - provides the consuming conversion of a value holding handles
- [non-send](/quest/m1/ffi-refs/non-send.md) - gives a borrow of a non-`Send` object a `std_ref` form, so its legacy lent handle has none left to keep
