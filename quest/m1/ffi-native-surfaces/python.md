# [S] Python core Ref/RefMut and direct owned-handle borrows

## Goal

Wire `Ref[T]` and `RefMut[T]` directly into `rust2-py` (keeping the `cp311-abi3` wheel floor) with single-signature owned-handle `&T`/`&mut T` parameters (migrating off legacy `Object::lent`/`Lender` and skipping throwaway strict `.as_ref()`/`.as_mut()` on owned handles) and `.pyi` stubs aligned with the runtime-checked scalar constructors check-once landed in [kixel-ai/rust2#1518](https://github.com/kixel-ai/rust2/pull/1518).

Non-goals: two-step `Loan[T]` context managers for resource-holding borrows (split to [kotlin-python-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-python-go-ergonomics.md)), replacing runtime scalar validation with unchecked `typing.NewType`, or changing `rust2-std`'s `std_ref` ABI.

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land Python `Ref[T]`/`RefMut[T]` and direct owned-handle parameters directly in the split `rust2-py` crate in `m1` without waiting on [iterators.md](/quest/m1/ffi-refs/iterators.md), moving two-step `Loan[T]` context managers to [kotlin-python-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-python-go-ergonomics.md) (rejected: landing throwaway strict `.as_ref()` on owned handles first; bundling with Kotlin).

- Wire `Ref[T]` and `RefMut[T]` over `std_ref` in `rust2-py` (migrating Python off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, and returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy).
- Accept owned object handles directly in `&T` / `&mut T` parameters through a single function signature (`Foo | Ref[Foo] | RefMut[Foo]` for `&T` and `Foo | RefMut[Foo]` for `&mut T` in `.pyi` stubs). The CPython adapter produces a call-scoped null-lender `std_ref` only at the FFI call site (never stored as a raw `std_ref`, while any variable typed `Ref[Foo]` holds the managed wrapper object). Keep [PR #1322](https://github.com/kixel-ai/rust2/pull/1322)'s round-3 strict `.as_ref()` for all shared value/container parameters (`record`, `Copy` scalars, `std.Str`, `&Vec<T>`, `&[u8]`, `&[T]`, `&Bytes`) and `.as_mut()` for non-container `&mut` values, leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md).
- Keep the already-landed runtime-checked constructors for `NonZero<T>`, `char`, and `std.Str` ([PR #1518](https://github.com/kixel-ai/rust2/pull/1518)), using `typing.NewType` only in `.pyi` stubs where static nominal separation helps.
- Update Python surface snapshots, `ffi/README.md`, and differential/`mypy`/`pyright` tests.

## Required

- [Core std_ref ABI and C references](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI, extractor region rules, and C runtime
- [Split direct-FFI backends](/quest/m1/ffi-split/direct-bindings.md) - provides the standalone `rust2-py` crate
