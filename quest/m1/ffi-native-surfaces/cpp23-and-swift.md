# [L] C++23 binding upgrade and Swift 6.4 native borrows and typed throws

## Goal

Drop C++17 and C++20 support from `rust2-ffi`'s C++ bindings in favor of C++23 (`std::expected<T, E>`, unconditional `std::span`/`<=>`/coroutines/`std::ranges`, `const T&`/`T&` owned-handle parameters, and `lifetimebound` annotations), and upgrade Swift 6.4 bindings to pass owned `~Copyable` handles directly as `borrowing`/`inout` parameters and use Swift 6.0 concrete typed throws (`throws(E)`, `throws(CheckError)`, `throws(CallError<E>)`) with zero experimental compiler flags.

Non-goals: bumping React Native's `rt.jsi.hpp` past React Native's own host C++ floor, enabling Swift's experimental `-enable-experimental-feature Lifetimes` flag (which stays tracked in [swift-bytes-span](/quest/m3/swift-bytes-span.md)), or changing `rust2-std`'s `std_ref` C ABI.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ target latest stable of every language, dropping C++17 and C++20 for C++23 in C++ bindings, and adopt Swift 6.4 concrete typed throws and direct `borrowing`/`inout` object parameters in `m1` before `moq` locks v1 (rejected: keeping C++17/C++20 `#ifdef` fallbacks; enabling experimental Swift `Lifetimes` flags; deferring to `m2`).

- **C++23 bindings (`ffi/src/cpp.rs`, `ffi/runtime/std.hpp`, C++ tests/docs):**
  - Drop C++17 and C++20 support in `cpp.rs`, `std.hpp`, `ffi/README.md`, and C++ test recipes in `ffi/justfile` and `ffi/msvc.ps1` (compiling at `-std=c++23` / MSVC's C++23 flag, preserving `-fno-exceptions -fno-rtti` support; leave React Native JSI's `rt.jsi.hpp` on its own host C++ floor).
  - Delete all C++17/C++20 `#if __cplusplus` fallback guards in `cpp.rs` and `std.hpp`; replace custom `rs::result<T, E>` with `std::expected<T, E>` (observing via `operator bool`, `operator*`, and `.error()` so `-fno-exceptions` builds cleanly, and handling unit errors cleanly via `std::expected<T, std::monostate>` if present); use `std::span`, `<=>`, `co_await` coroutines, and `std::ranges` unconditionally.
  - Accept owned object handles directly as `const T&` (`&T`) and `T&` (`&mut T`) parameters alongside `Ref<T>`/`RefMut<T>` (passing a null-lender `std_ref` for owned handles), while keeping explicit `.as_ref()`/`.as_mut()` Rust-owned nodes for value types (`record`, `Vec`, `Bytes`, `str`) with escaping lifetimes or in-place mutation.
  - Guard `[[clang::lifetimebound]]` / `[[msvc::lifetimebound]]` via `__has_cpp_attribute(...)` on methods returning `Ref<T>`/`RefMut<T>` so Clang and MSVC warn/error on dangling temporary borrows while GCC, Clang, and MSVC all pass `-Wall -Wextra -Werror`.
- **Swift 6.4 bindings (`ffi/src/swift.rs`, `ffi/runtime/rt.swift`):**
  - Pass owned `~Copyable` object handles directly as `borrowing T` (`&T`) and `inout T` (`&mut T`) parameters (passing a null-lender `std_ref`) beside `Ref<T>`/`RefMut<T>`, keeping explicit `.asRef()`/`.asMut()` for value types and keeping `Ref<T>`/`RefMut<T>` for borrowed returns until [swift-bytes-span](/quest/m3/swift-bytes-span.md) lands stable `Lifetimes`.
  - Adopt Swift 6.0 concrete typed throws (which require no new OS runtime back-deployment on macOS 13 / iOS 16): emit `throws(E)` for pure-value `Result<T, E>` functions (where no handle `CheckError` can fail), `throws(CheckError)` for infallible handle functions, and a 2-case `enum CallError<E: Error>: Error { case check(CheckError); case err(E) }` (`throws(CallError<E>)`) when both `CheckError` and a Rust error `E` can occur, keeping `Copyable` box wrapping for non-`Copyable` Rust error objects so Swift's `Error: Copyable` requirement holds.
- Update C++ and Swift surface snapshots, `ffi/README.md`, and differential/compile-fail tests on Linux, macOS, and Windows (MSVC).

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI and `Ref`/`RefMut` baseline
- [Always emit status on handle-taking functions](/quest/m1/ffi-status-stability.md) - settles which Swift functions can throw `CheckError`
