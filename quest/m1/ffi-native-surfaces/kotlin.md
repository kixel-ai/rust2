# [S] Kotlin core Ref/RefMut and capability interfaces

## Goal

Wire `Ref<T>` and `RefMut<T>` directly into `rust2-kt` (keeping the Kotlin 2.2 / JVM 1.8 floor with zero beta compiler flags) with single-signature `FooRef`/`FooRefMut` capability interfaces implemented by owned handles and generated per-handle borrowed subclasses (migrating off legacy `Object::lent`/`Lender` and skipping throwaway strict `.asRef()`/`.asMut()` on owned handles).

Non-goals: zero-allocation `inline` `with*` scoped helpers with `contract` (split to [kotlin-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-go-ergonomics.md)), enabling Kotlin's beta `-Xcontext-parameters` flag, or dropping `AutoCloseable` for escaping/async uses.

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land Kotlin `Ref<T>`/`RefMut<T>` and `FooRef`/`FooRefMut` interfaces directly in the split `rust2-kt` crate in `m1` without waiting on [iterators.md](/quest/m1/ffi-refs/iterators.md), moving `inline`+`contract` `with*` scoped helpers to [kotlin-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-go-ergonomics.md) (rejected: Kotlin beta `-Xcontext-parameters`; landing throwaway strict `.asRef()` on owned handles first; bundling with Python).

- Wire `Ref<T>` and `RefMut<T>` over `std_ref` in `rust2-kt` (migrating Kotlin off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy).
- Emit capability interfaces `interface FooRef` (`&self` methods) and `interface FooRefMut : FooRef` (`&mut self` methods), implemented by owned `Foo` and by generated concrete per-handle borrowed subclasses (specializing `Ref<Foo>` / `RefMut<Foo>`), and return those concrete borrowed types for `&Foo` / `&mut Foo` so both owned handles and returned borrows pass directly to single-signature `&T` (`FooRef`) and `&mut T` (`FooRefMut`) parameters with zero wrapper allocation and zero overloads. The JNI adapter produces a call-scoped null-lender `std_ref` for owned handles only at the FFI call site (never stored as a raw `std_ref`). Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.asRef()` for escaping shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`; non-escaping sync `&T` value parameters follow [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md)) and `.asMut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md), building on the check-once types landed in [PR #1528](https://github.com/kixel-ai/rust2/pull/1528).
- Update Kotlin surface snapshots, `ffi/README.md`, and tests (including `FooRef`/`FooRefMut` negative compile tests).

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value-node `.as_ref()`/`.as_mut()` runtime its shared value parameters take
- [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md) - settles whether non-escaping sync `&T` value parameters use call-scoped views or value-node `.as_ref()` before Kotlin locks its surface
- [reserve-commit](/quest/m1/ffi-refs/reserve-commit.md) - provides the consuming conversion of a value holding handles
- [non-send](/quest/m1/ffi-refs/non-send.md) - gives a borrow of a non-`Send` object a `std_ref` form, so its legacy lent handle has none left to keep
