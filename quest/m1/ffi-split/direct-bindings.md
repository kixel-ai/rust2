# [L] Split direct-FFI backends into stable rust2-py and rust2-kt crates

## Goal

Split the Python (CPython C-API) and Kotlin (JNI) backends into standalone stable-Rust crates `rust2-py` and `rust2-kt` consuming `rust2-ir`, `rust2-c` (for the shared C ABI glue functions and layouts that ordinary Python methods and JNI conversions call), and `rust2-std`, keeping the CPython and JNI adapters cleanly isolated in their own crates and moving their runtime assets (`python.rs`, `rt.py`, `std.py`, `jni.rs`, `rt.kt`, `types.kt`, `FastNative.kt`) and packaging logic from `ffi/release/package.py` into each crate.

Non-goals: rewriting Python or Kotlin binding semantics or changing generated public APIs.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ give direct-FFI backends (`rust2-py`, `rust2-kt`) their own stable crates over `rust2-ir`, `rust2-c`, and `rust2-std` so each owns its CPython/JNI adapter, runtime, and packager on stable Rust.

- `rust2-py` reads `api.json` + Cargo handoff (`rust2-ir`) and uses `rust2-c` for the generated `crate::{c_name}` glue functions ordinary Python methods call, while owning the CPython extension adapter (`ffi/runtime/python.rs` moved into `rust2-py`), `.py`/`.pyi` bindings, and PEP 517 wheel/sdist packaging.
- `rust2-kt` reads `api.json` + Cargo handoff (`rust2-ir`) and uses `rust2-c` for generated C layouts that JNI conversions rely on, while owning the JNI adapter (`ffi/runtime/jni.rs` moved into `rust2-kt`), Kotlin bindings, ProGuard rules, and JAR/AAR Maven packaging.
- Both crates compile on stable Rust with zero `rustc_private`, run standalone (`rust2-py --api ...`, `rust2-kt --api ...`) and via the `rust2-ffi` umbrella CLI, and pass all existing differential and surface tests.

## Required

- [Extract stable rust2-ir and rust2-extract](/quest/m1/ffi-split/ir-and-extract.md) - provides stable `rust2-ir`, `api.json`, and Cargo handoff context
- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides stable `rust2-c` glue functions and C layouts used by Python and JNI adapters
- [Per-language std binding packages](/quest/m1/ffi-rs/std-packages/README.md) - avoids file-move conflicts with open PR #1313
