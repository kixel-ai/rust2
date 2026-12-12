# [M] Kotlin inline+contract with*, Python Loan context managers, and Go iter.Seq2 + With* helpers

## Goal

Add the scoped-borrow and native-iterator ergonomics deferred from `m1` across `rust2-kt`, `rust2-py`, and `rust2-go`: zero-allocation Kotlin `inline` `with*` scoped helpers with `contract { callsInPlace(..., EXACTLY_ONCE) }`, Python two-step `Loan[T]` context managers for resource-holding borrows, and Go 1.23+ `iter.Seq2[Item, error]` lazy iterators alongside `With*` scoped helpers.

Non-goals: enabling Kotlin's beta `-Xcontext-parameters` flag, wrapping lock-free Python epoch `Ref[T]` values in mandatory `Loan` context managers, dropping Go's manual `Next()`/`Close()` stepping or synthesizing `collect()`, or changing `rust2-std`'s `std_ref` ABI.

## Plan

Split from [ffi-native-surfaces/kotlin.md](/quest/m1/ffi-native-surfaces/kotlin.md), [ffi-native-surfaces/python.md](/quest/m1/ffi-native-surfaces/python.md), and [ffi-native-surfaces/go.md](/quest/m1/ffi-native-surfaces/go.md) on 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ decouple `m1`'s core `std_ref` migration from [iterators.md](/quest/m1/ffi-refs/iterators.md) and scoped-helper sugar so `remove-legacy-lender` lands faster, and ship all three languages' scoped/iterator ergonomics here in `m2`.

- **Kotlin (`rust2-kt`):**
  - Emit zero-allocation `inline` `with*` scoped helpers with `contract { callsInPlace(block, InvocationKind.EXACTLY_ONCE) }` for borrowing iterators, guards with drop glue, and value-node loans (guaranteeing `close()` in `finally` while letting Kotlin prove definite assignment and allow non-local `return`), alongside `AutoCloseable` for escaping/async uses.
  - Add `callsInPlace` definite-assignment tests.
- **Python (`rust2-py`):**
  - Return a two-step `Loan[T]` context manager (exposing only `__enter__() -> T` and `__exit__()` with none of `T`'s methods) for calls that create a resource-holding borrow (borrowing iterators, borrowing structs with drop glue / guards, and Rust-owned value-node `.as_ref()`/`.as_mut()` loans), while bare lock-free 4-word epoch `Ref[T]` / `RefMut[T]` values stay directly usable inside `with` blocks and `for` loops (`contextlib.ExitStack` handles multiple simultaneous loans).
  - Add `mypy`/`pyright` negative tests proving calling `T`'s methods on `Loan[T]` before `with` entry fails.
- **Go (`rust2-go`):**
  - Expose Go 1.23+ `iter.Seq2[Item, error]` on synchronous lazy iterators: call `Next()` lazily per iteration, yield any `Outlived` or `ErrClosed` check error as the final pair (matching `All(ctx)` streams and Go's error rule), run `defer it.Close()` immediately on `break`, `return`, or `panic`, preserve non-lending item lifetimes for `Ref[Item]` tied to root lenders, and keep `Next()`/`Close()` for manual stepping and lockstep iteration.
  - Add scoped `With*` helpers (`func(r Ref[T]) error`) for borrowing structs with drop glue (guards) and value-node loans so callers cannot forget `defer Close()`.
  - Add differential tests including `iter.Seq2` early `break`/panic cleanup and mid-loop lender-close `ErrClosed`/`Outlived` errors.
- Update Kotlin, Python, and Go surface snapshots and `ffi/README.md`.

## Required

- [Kotlin core Ref/RefMut and capability interfaces](/quest/m1/ffi-native-surfaces/kotlin.md) - establishes `Ref`/`RefMut` and `FooRef`/`FooRefMut` in `rust2-kt`
- [Python core Ref/RefMut and direct owned-handle borrows](/quest/m1/ffi-native-surfaces/python.md) - establishes `Ref`/`RefMut` and union parameters in `rust2-py`
- [Go core concrete Ref/RefMut](/quest/m1/ffi-native-surfaces/go.md) - establishes concrete `Ref[T]`/`RefMut[T]` in `rust2-go`
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides lazy borrowing iterators wrapped by Kotlin `with*`, Python `Loan[T]`, and Go `iter.Seq2`
