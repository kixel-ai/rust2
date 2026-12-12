# [L] Split direct-FFI backends into stable rust2-py and rust2-kt crates

## Goal

Split the Python (CPython C-API) and Kotlin (JNI) backends into standalone stable-Rust crates `ffi/py` (`rust2-py`) and `ffi/kt` (`rust2-kt`) consuming `rust2-ir`, `rust2-c` (for the shared C ABI glue functions and layouts that ordinary Python methods and JNI conversions call), and `rust2-std`, keeping the CPython and JNI adapters cleanly isolated in their own crates and moving their runtime assets (`python.rs`, `rt.py`, `std.py`, `jni.rs`, `rt.kt`, `types.kt`, `FastNative.kt`) and language tests into each crate.

Non-goals: rewriting Python or Kotlin binding semantics, migrating `ffi/release/package.py` or `central.sh` (owned by [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md)), or changing generated public APIs.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ give direct-FFI backends (`rust2-py`, `rust2-kt`) their own stable crates over `rust2-ir`, `rust2-c`, and `rust2-std` so each owns its CPython/JNI adapter and runtime on stable Rust.
Amended 2026-12-11 (maintainer, `/quest-plan` and PR #1602 review in `rust2`): ✅ place both as vertical slices at `ffi/py/` and `ffi/kt/` in the root stable workspace, applying only path-only updates in `ffi/release/package.py` (including baseline archive path mappings for moved files like `std.py` and `types.kt`) so legacy std freeze and PyPI/Maven checks stay green until [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md) ports packaging to Rust.

- `ffi/py` (`rust2-py`) reads the API through `rust2-ir` and uses `rust2-c` for the generated `crate::{c_name}` glue functions ordinary Python methods call, while owning the CPython extension adapter (`ffi/runtime/python.rs` moved into `ffi/py`), `.py`/`.pyi` bindings, and Python language/moq tests.
- `ffi/kt` (`rust2-kt`) reads the API through `rust2-ir` and uses `rust2-c` for generated C layouts that JNI conversions rely on, while owning the JNI adapter (`ffi/runtime/jni.rs` moved into `ffi/kt`), Kotlin bindings, ProGuard rules, and Kotlin language/moq tests.
- Both crates compile on stable Rust with zero `rustc_private`, run as libraries the `rust2-ffi` orchestrator calls (standalone binaries and the extract-to-umbrella handoff are [js-bindings](/quest/m1/ffi-split/js-bindings.md)'s to decide, per the 2026-12-12 revision of [c-and-c-bindings](/quest/m1/ffi-split/c-and-c-bindings.md)), and pass all existing differential and surface tests.

## Required

- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides stable `rust2-c` glue functions and C layouts used by Python and JNI adapters
