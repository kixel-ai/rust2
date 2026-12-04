# [M] Python 3.14 Loan context managers and Kotlin 2.4 inline scoped borrows

## Goal

Upgrade `rust2-ffi`'s Python 3.14 bindings to wrap resource-holding borrows (borrowing iterators, guards with drop glue, and Rust-owned value-node `.as_ref()`/`.as_mut()` loans) in a two-step `Loan[T]` context manager (enforcing `with` in `mypy`/`pyright`), accept owned object handles directly in `&T`/`&mut T` parameters via `.pyi` stub protocols, and coordinate zero-cost `typing.NewType` checked scalar stubs; and upgrade Kotlin 2.4 bindings to emit zero-allocation `inline` `with*` scoped helpers with `contract { callsInPlace(..., EXACTLY_ONCE) }` and zero-cost `@JvmInline value class` read-only `Ref` parameter views for owned handles (with zero beta compiler flags).

Non-goals: wrapping lock-free epoch `Ref[T]` values in mandatory `Loan` context managers when they hold no lock between calls, enabling Kotlin's beta `-Xcontext-parameters` flag, or duplicating [check-once](/quest/m1/ffi-rs/check-once.md)'s scalar validation implementation.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ adopt Python 3.14 `Loan` context managers and Kotlin 2.4 stable `inline`+`contract`+`@JvmInline` surfaces in `m1` before `moq` locks v1 (rejected: Kotlin beta `-Xcontext-parameters`; strictly omitting escaping borrows; deferring to `m2`).

- **Python 3.14 (`ffi/src/python.rs`, `ffi/runtime/python.rs`, `ffi/runtime/rt.py`):**
  - Return a two-step `Loan[T]` context manager (exposing only `__enter__() -> T` and `__exit__()` with none of `T`'s methods) for calls that create a **resource-holding borrow** (borrowing iterators, borrowing structs with drop glue / guards, and Rust-owned value-node `.as_ref()`/`.as_mut()` loans) so `mypy` and `pyright` statically force `with` (and `contextlib.ExitStack` supports multiple simultaneous loans), while bare lock-free 4-word epoch `Ref[T]` / `RefMut[T]` values stay directly usable inside `with` blocks and `for` loops.
  - Allow owned object handles to pass directly to `&T` / `&mut T` parameters (converting to a null-lender `std_ref` in the CPython adapter, typed via read/mut protocols in `.pyi` stubs), keeping explicit `.as_ref()`/`.as_mut()` for value types with escaping lifetimes or in-place mutation.
  - Coordinate zero-runtime-cost `typing.NewType` checked scalar stubs with [check-once](/quest/m1/ffi-rs/check-once.md).
- **Kotlin 2.4 (`ffi/src/kotlin.rs`, `ffi/runtime/rt.kt`, `ffi/runtime/types.kt`):**
  - Emit zero-allocation `inline` `with*` scoped helpers with `contract { callsInPlace(block, InvocationKind.EXACTLY_ONCE) }` for borrowing iterators, guards with drop glue, and value-node loans (guaranteeing `close()` in `finally` while letting Kotlin prove definite assignment and allow non-local `return`), alongside `AutoCloseable` for escaping/async uses.
  - Use zero-cost `@JvmInline value class` / interface read-only `Ref` views so owned object handles pass directly to `&T` / `&mut T` parameters without wrapper allocation (keeping explicit `.asRef()`/`.asMut()` for value types, and skipping beta `-Xcontext-parameters`).
- Update Python and Kotlin surface snapshots, `ffi/README.md`, and tests (including `mypy`/`pyright` negative type-check tests proving `Loan[T]` cannot be used without `with`, and Kotlin `callsInPlace` definite-assignment tests).

## Required

- [Ref and RefMut](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI and `Ref`/`RefMut` runtime
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides borrowing iterators wrapped by Python `Loan` and Kotlin `inline` `with*` helpers
