# [M] Python Loan context managers and Kotlin inline scoped borrows and Ref interfaces

## Goal

Upgrade `rust2-ffi`'s Python bindings (keeping `cp311-abi3` and `cp315-abi3t` floors) to wrap resource-holding borrows (borrowing iterators, guards with drop glue, and Rust-owned value-node `.as_ref()`/`.as_mut()` loans) in a two-step `Loan[T]` context manager so accessing `T`'s methods before `with` entry fails `mypy`/`pyright`, accept owned object handles directly in single-signature `&T`/`&mut T` parameters, and align `.pyi` type stubs with [check-once](/quest/m1/ffi-rs/check-once.md)'s runtime-checked scalar constructors; and upgrade Kotlin bindings (keeping the Kotlin 2.2 / JVM 1.8 floor with zero beta compiler flags) to emit zero-allocation `inline` `with*` scoped helpers with `contract { callsInPlace(..., EXACTLY_ONCE) }` and single-signature `FooRef`/`FooRefMut` interfaces implemented by owned handles, `Ref<Foo>`, and `RefMut<Foo>`.

Non-goals: wrapping lock-free epoch `Ref[T]` values in mandatory `Loan` context managers when they hold no lock between calls, replacing [check-once](/quest/m1/ffi-rs/check-once.md)'s runtime scalar validation with unchecked `typing.NewType`, claiming `mypy`/`pyright` catch unused `Loan` objects or raw `__enter__()` calls, or enabling Kotlin's beta `-Xcontext-parameters` flag.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ adopt Python `Loan` context managers and Kotlin stable `inline`+`contract`+interface surfaces in `m1` before `moq` locks v1 (rejected: Kotlin beta `-Xcontext-parameters`; strictly omitting escaping borrows; deferring to `m2`).

- **Python (`ffi/src/python.rs`, `ffi/runtime/python.rs`, `ffi/runtime/rt.py`, keeping `cp311-abi3` and `cp315-abi3t` floors):**
  - Return a two-step `Loan[T]` context manager (exposing only `__enter__() -> T` and `__exit__()` with none of `T`'s methods) for calls that create a **resource-holding borrow** (borrowing iterators, borrowing structs with drop glue / guards, and Rust-owned value-node `.as_ref()`/`.as_mut()` loans), while bare lock-free 4-word epoch `Ref[T]` / `RefMut[T]` values stay directly usable inside `with` blocks and `for` loops (and `contextlib.ExitStack` handles multiple simultaneous loans). Static typing prevents calling `T`'s methods on `Loan[T]` before entry (`mypy`/`pyright`); runtime `__exit__` and finalizers enforce cleanup (do not claim `mypy`/`pyright` reject unused `loan = make_loan()` or raw `loan.__enter__()`).
  - Allow owned object handles to pass directly to `&T` / `&mut T` parameters through a single function signature (typed as `Foo | Ref[Foo] | RefMut[Foo]` for `&T` and `Foo | RefMut[Foo]` for `&mut T` in `.pyi` stubs, with the CPython adapter producing a null-lender `std_ref` for owned handles), keeping [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.as_ref()`/`.as_mut()` rule unconditionally for all value types (`record`, `Vec`, `Bytes`, `str`, `Copy` scalars).
  - Keep runtime-checked constructors for `NonZero<T>`, `char`, and `std.Str` per [check-once](/quest/m1/ffi-rs/check-once.md) (so `NonZeroU16(0)` fails at conversion, never crossing unchecked into Rust); use `typing.NewType` only in `.pyi` stubs where static nominal separation helps over those runtime-checked constructors.
- **Kotlin (`ffi/src/kotlin.rs`, `ffi/runtime/rt.kt`, `ffi/runtime/types.kt`, keeping Kotlin 2.2 / JVM 1.8 floor, tested on Kotlin 2.4):**
  - Emit zero-allocation `inline` `with*` scoped helpers with `contract { callsInPlace(block, InvocationKind.EXACTLY_ONCE) }` for borrowing iterators, guards with drop glue, and value-node loans (guaranteeing `close()` in `finally` while letting Kotlin prove definite assignment and allow non-local `return`), alongside `AutoCloseable` for escaping/async uses.
  - Emit capability interfaces `interface FooRef` (`&self` methods) and `interface FooRefMut : FooRef` (`&mut self` methods), implemented by owned `Foo`, `Ref<Foo>`, and `RefMut<Foo>`, so owned object handles pass directly to single-signature `&T` (`FooRef`) and `&mut T` (`FooRefMut`) parameters with zero wrapper allocation and zero overloads (keeping round 3's strict `.asRef()`/`.asMut()` unconditionally for all value types, and skipping beta `-Xcontext-parameters`).
- Update Python and Kotlin surface snapshots, `ffi/README.md`, and tests (including `mypy`/`pyright` negative type-check tests proving calling `T`'s methods on `Loan[T]` before entry fails, runtime checked-constructor tests for `NonZero`/`char`, and Kotlin `callsInPlace` definite-assignment and `FooRef`/`FooRefMut` negative compile tests).

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI and `Ref`/`RefMut` runtime
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides borrowing iterators wrapped by Python `Loan` and Kotlin `inline` `with*` helpers
