# [S] Dart capability interfaces for direct owned-handle Ref parameters

## Goal

Upgrade `rust2-ffi`'s Dart bindings (keeping the Dart 3.10+ consumer floor, tested on Dart 3.13/3.14) to emit zero-allocation `abstract interface class` capability views (`FooRef` and `FooRefMut implements FooRef`) implemented by owned `final class Foo` and by generated concrete per-handle borrowed subclasses (used on `&Foo`/`&mut Foo` returns) so both owned object handles and returned borrows pass directly to single-signature `&T` and `&mut T` parameters with zero overloads while `dart analyze` statically blocks calling `&mut self` on `FooRef` or consuming `FooRefMut`.

Non-goals: duplicating [check-once](/quest/m1/ffi-rs/check-once.md)'s `extension type` wrappers for `NonZero<T>` and `char`, or replacing Dart's existing off-isolate native nursery finalization (`ffi/runtime/std/dart.rs`, which already frees handles off-isolate at a fraction of `NativeFinalizer`'s attach/detach cost).

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ adopt Dart single-signature parameter capability interfaces for owned object handles in `m1` before `moq` locks v1, retaining Dart's existing off-isolate nursery finalization path (rejected: deferring to `m2`; migrating to `NativeFinalizer`).

- **Single-signature capability interfaces (`ffi/src/dart.rs`, `ffi/runtime/rt.dart`):**
  - Emit `abstract interface class FooRef` (`&self` methods) and `abstract interface class FooRefMut implements FooRef` (`&mut self` methods), implemented by owned `final class Foo extends _Object` and by generated concrete per-handle borrowed subclasses (specializing `Ref<Foo>` / `RefMut<Foo>`, since Dart cannot add an interface conformance to a single generic instantiation of `Ref<T>`), and expose those concrete borrowed types on generated `&Foo` / `&mut Foo` returns so both owned handles and returned borrows pass directly to `&T` (`FooRef`) and `&mut T` (`FooRefMut`) parameters with zero wrapper allocation and zero overloads (passing a null-lender `std_ref` for owned handles), while `dart analyze` statically rejects mutating through `FooRef` or consuming through `FooRefMut`.
  - Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict Rust-owned `.asRef()`/`.asMut()` rule unconditionally for all value types (`record`, `Vec`, `Bytes`, `str`, `Copy` scalars).
  - Keep Dart's existing native nursery finalizable-handle callback in `ffi/runtime/std/dart.rs` and `ffi/runtime/rt.dart` untouched (and `!Send` handles on their Rust-owned home thread).
- Update Dart surface snapshots, `ffi/README.md`, and tests (including `dart analyze` negative tests proving capability separation between `Foo`, `FooRefMut`, and `FooRef`).

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI and `Ref`/`RefMut` runtime
