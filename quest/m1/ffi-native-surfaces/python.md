# [S] Python Ref/RefMut, Loan context managers, and direct owned-handle borrows

## Goal

Wire `Ref[T]` and `RefMut[T]` directly into `rust2-py` (keeping the `cp311-abi3` wheel floor) with single-signature owned-handle `&T`/`&mut T` parameters (migrating off legacy `Object::lent`/`Lender` and skipping throwaway strict `.as_ref()`/`.as_mut()` on owned handles), two-step `Loan[T]` context managers for resource-holding borrows (guards with drop glue and value-node `.as_ref()`/`.as_mut()` loans — keeping the v1 return shape settled before `moq` locks v1, with borrowing iterators adopting the same `Loan[T]` type in [iterators.md](/quest/m1/ffi-refs/iterators.md)), and `.pyi` stubs aligned with the runtime-checked scalar constructors check-once landed in [kixel-ai/rust2#1518](https://github.com/kixel-ai/rust2/pull/1518).

Non-goals: wrapping lock-free epoch `Ref[T]` values in mandatory `Loan` context managers when they hold no lock between calls, replacing runtime scalar validation with unchecked `typing.NewType`, claiming `mypy`/`pyright` catch unused `Loan` objects or raw `__enter__()` calls, or blocking this quest on [iterators.md](/quest/m1/ffi-refs/iterators.md).

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land Python `Ref[T]`/`RefMut[T]`, `Loan[T]` context managers (for guards with drop glue and value-node `.as_ref()`/`.as_mut()` loans so v1 return types never break post-v1), and direct owned-handle parameters directly in the split `rust2-py` crate in `m1` without waiting on [iterators.md](/quest/m1/ffi-refs/iterators.md) (which wraps borrowing iterators in the same `Loan[T]` type once `iterators.md` lands; rejected: landing throwaway strict `.as_ref()` on owned handles first; changing guard/value-node return types from bare `Ref[T]` to `Loan[T]` post-v1; bundling with Kotlin).

- Wire `Ref[T]` and `RefMut[T]` over `std_ref` in `rust2-py` (migrating Python off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy).
- Return a two-step `Loan[T]` context manager (exposing only `__enter__() -> T` and `__exit__()` with none of `T`'s methods) for calls that create a resource-holding borrow (borrowing structs with drop glue / guards and Rust-owned value-node `.as_ref()`/`.as_mut()` loans, with borrowing iterators reusing `Loan[T]` in [iterators.md](/quest/m1/ffi-refs/iterators.md)), while bare lock-free 4-word epoch `Ref[T]` / `RefMut[T]` values stay directly usable inside `with` blocks and `for` loops (`contextlib.ExitStack` handles multiple simultaneous loans).
- Accept owned object handles directly in `&T` / `&mut T` parameters through a single function signature (`Foo | Ref[Foo] | RefMut[Foo]` for `&T` and `Foo | RefMut[Foo]` for `&mut T` in `.pyi` stubs). The CPython adapter produces a call-scoped null-lender `std_ref` only at the FFI call site (never stored as a raw `std_ref`, while any variable typed `Ref[Foo]` holds the managed wrapper object). Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.as_ref()` for escaping shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`; non-escaping sync `&T` value parameters follow [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md)) and `.as_mut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md).
- Keep the already-landed runtime-checked constructors for `NonZero<T>`, `char`, and `std.Str` ([PR #1518](https://github.com/kixel-ai/rust2/pull/1518)), using `typing.NewType` only in `.pyi` stubs where static nominal separation helps.
- Update Python surface snapshots, `ffi/README.md`, and tests (including `mypy`/`pyright` negative tests proving calling `T`'s methods on `Loan[T]` before `with` entry fails).

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value-node `.as_ref()`/`.as_mut()` runtime its shared value parameters take
- [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md) - settles whether non-escaping sync `&T` value parameters use call-scoped views or value-node `.as_ref()` before Python locks its surface
- [reserve-commit](/quest/m1/ffi-refs/reserve-commit.md) - provides the consuming conversion of a value holding handles
- [non-send](/quest/m1/ffi-refs/non-send.md) - gives a borrow of a non-`Send` object a `std_ref` form, so its legacy lent handle has none left to keep
