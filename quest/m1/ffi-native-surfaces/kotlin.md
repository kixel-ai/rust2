# [S] Kotlin Ref/RefMut, inline scoped borrows, and Ref capability interfaces

## Goal

Wire `Ref<T>` and `RefMut<T>` directly into `rust2-kt` (keeping the Kotlin 2.2 / JVM 1.8 floor with zero beta compiler flags) with single-signature `FooRef`/`FooRefMut` capability interfaces implemented by owned handles and generated per-handle borrowed subclasses (skipping throwaway strict `.asRef()`/`.asMut()` on owned handles), plus zero-allocation `inline` `with*` scoped helpers with `contract { callsInPlace(..., EXACTLY_ONCE) }`.

Non-goals: enabling Kotlin's beta `-Xcontext-parameters` flag, or dropping `AutoCloseable` for escaping/async uses.

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ land Kotlin `Ref<T>`/`RefMut<T>`, `inline`+`contract` scoped helpers, and `FooRef`/`FooRefMut` interfaces directly in the split `rust2-kt` crate, split from Python (rejected: Kotlin beta `-Xcontext-parameters`; landing throwaway strict `.asRef()` on owned handles first; bundling with Python).

- Wire `Ref<T>` and `RefMut<T>` over `std_ref` in `rust2-kt` (migrating Kotlin off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy).
- Emit zero-allocation `inline` `with*` scoped helpers with `contract { callsInPlace(block, InvocationKind.EXACTLY_ONCE) }` for borrowing iterators, guards with drop glue, and value-node loans (guaranteeing `close()` in `finally` while letting Kotlin prove definite assignment and allow non-local `return`), alongside `AutoCloseable` for escaping/async uses.
- Emit capability interfaces `interface FooRef` (`&self` methods) and `interface FooRefMut : FooRef` (`&mut self` methods), implemented by owned `Foo` and by generated concrete per-handle borrowed subclasses (specializing `Ref<Foo>` / `RefMut<Foo>`), and return those concrete borrowed types for `&Foo` / `&mut Foo` so both owned handles and returned borrows pass directly to single-signature `&T` (`FooRef`) and `&mut T` (`FooRefMut`) parameters with zero wrapper allocation and zero overloads. The JNI adapter produces a call-scoped null-lender `std_ref` for owned handles only at the FFI call site (never stored as a raw `std_ref`). Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.asRef()` for all shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`) and `.asMut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md), building on the check-once types landed in [PR #1528](https://github.com/kixel-ai/rust2/pull/1528).
- Update Kotlin surface snapshots, `ffi/README.md`, and tests (including `callsInPlace` definite-assignment and `FooRef`/`FooRefMut` negative compile tests).

## Required

- [Core std_ref ABI and C references](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI, extractor region rules, and C runtime
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides borrowing iterators wrapped by Kotlin `inline` `with*` helpers
- [Split direct-FFI backends](/quest/m1/ffi-split/direct-bindings.md) - provides the standalone `rust2-kt` crate
