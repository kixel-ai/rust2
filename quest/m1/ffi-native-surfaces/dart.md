# [S] Dart 3.14 extension type Ref views and NativeFinalizer for Send handles

## Goal

Upgrade `rust2-ffi`'s Dart 3.14 bindings to emit zero-cost `extension type` capability views for `&T` and `&mut T` parameters over owned object handles (so owned handles pass directly with zero allocation while `dart analyze` blocks calling `&mut self` on `&T` or consuming `&mut T`), and use `dart:ffi` `NativeFinalizer` for `Send` handles whose `_free` requires no isolate-thread hop while keeping `!Send` handles on the isolate home's drain queue.

Non-goals: duplicating [check-once](/quest/m1/ffi-rs/check-once.md)'s `extension type` wrappers for `NonZero<T>` and `char`, or moving `!Send` handles off the isolate home's drain queue.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ adopt Dart 3.14 `extension type` parameter capability views and `NativeFinalizer` for `Send` handles in `m1` before `moq` locks v1 (rejected: deferring to `m2`).

- **Zero-cost `extension type` parameter capability views (`ffi/src/dart.rs`, `ffi/runtime/rt.dart`):**
  - Emit Dart 3.3+ `extension type` views separating `&self` (`Ref<T>`), `&mut self` (`RefMut<T>`), and owned capabilities so owned object handles pass directly to `&T` and `&mut T` parameters with zero runtime allocation (passing a null-lender `std_ref`), while `dart analyze` statically rejects mutating through `&T` or consuming through `&mut T`.
  - Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s explicit Rust-owned `.asRef()`/`.asMut()` node for value types (`record`, `Vec`, `Bytes`, `str`) with escaping lifetimes or in-place mutation, and keep runtime `Ref<T>`/`RefMut<T>` objects for borrowed returns.
- **`NativeFinalizer` for `Send` handles (`ffi/src/dart.rs`, `ffi/runtime/rt.dart`):**
  - Attach `dart:ffi` `NativeFinalizer` (pointing directly at `<T>_free` or a thread-safe native free trampoline) to `Send` handles so GC releases them without hopping back onto the Dart isolate thread, while keeping `!Send` handles (and borrowing structs with `!Send` affinity) on the isolate home's drain queue.
- Update Dart surface snapshots, `ffi/README.md`, and tests (including `dart analyze` negative tests proving capability separation and `Send`/`!Send` finalizer regression tests).

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI and `Ref`/`RefMut` runtime
