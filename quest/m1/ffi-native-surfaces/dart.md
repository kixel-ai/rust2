# [S] Dart Ref/RefMut and capability interfaces for direct owned-handle borrows

## Goal

Wire `Ref<T>` and `RefMut<T>` directly into `rust2-dart` (keeping the Dart 3.10+ consumer floor, tested on Dart 3.13/3.14) with zero-allocation `abstract interface class` capability views (`FooRef` and `FooRefMut implements FooRef`) implemented by owned `final class Foo` and by generated concrete per-handle borrowed subclasses (used on `&Foo`/`&mut Foo` returns) so both owned object handles and returned borrows pass directly to single-signature `&T` and `&mut T` parameters with zero overloads while `dart analyze` statically blocks calling `&mut self` on `FooRef` or consuming `FooRefMut`.

Non-goals: duplicating [check-once](/quest/m1/ffi-rs/check-once.md)'s `extension type` wrappers for `NonZero<T>` and `char`, or replacing Dart's existing off-isolate native nursery finalization (`ffi/runtime/std/dart.rs`, which already frees handles off-isolate at a fraction of `NativeFinalizer`'s attach/detach cost).

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ adopt Dart single-signature parameter capability interfaces for owned object handles in `m1` before `moq` locks v1, retaining Dart's existing off-isolate nursery finalization path (rejected: deferring to `m2`; migrating to `NativeFinalizer`).

- **Direct `Ref`/`RefMut` wiring and capability interfaces (`rust2-dart`, `ffi/runtime/rt.dart`):**
  - Wire `Ref<T>` and `RefMut<T>` over `std_ref` (migrating Dart off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy).
  - Emit `abstract interface class FooRef` (`&self` methods) and `abstract interface class FooRefMut implements FooRef` (`&mut self` methods), implemented by owned `final class Foo extends _Object` and by generated concrete per-handle borrowed subclasses (specializing `Ref<Foo>` / `RefMut<Foo>`), and expose those concrete borrowed types on generated `&Foo` / `&mut Foo` returns so both owned handles and returned borrows pass directly to `&T` (`FooRef`) and `&mut T` (`FooRefMut`) parameters with zero wrapper allocation and zero overloads. The FFI call adapter produces a call-scoped null-lender `std_ref` for owned handles only at the FFI call site (never stored as a raw `std_ref`), while `dart analyze` statically rejects mutating through `FooRef` or consuming through `FooRefMut`.
  - Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict Rust-owned `.asRef()` for all shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`) and `.asMut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md).
  - Keep Dart's existing native nursery finalizable-handle callback in `ffi/runtime/std/dart.rs` and `ffi/runtime/rt.dart` untouched (and `!Send` handles on their Rust-owned home thread).
- Update Dart surface snapshots, `ffi/README.md`, and tests (including `dart analyze` negative tests proving capability separation between `Foo`, `FooRefMut`, and `FooRef`).

## Required

- [Core std_ref ABI and C references](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI, extractor region rules, and C runtime
- [Check-once value wrappers](/quest/m1/ffi-rs/check-once.md) - settles Dart's `std.Str`, `NonZero`, and `char` `extension type` wrappers first
- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides the standalone `rust2-dart` crate
