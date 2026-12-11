# [L] Split direct-FFI backends into stable rust2-py and rust2-kt crates

## Goal

Split the Python (CPython C-API) and Kotlin (JNI) backends into standalone stable-Rust crates `rust2-py` and `rust2-kt` consuming `rust2-ir`, `rust2-c` (for the shared C ABI glue functions and layouts that ordinary Python methods and JNI conversions call), and `rust2-std`, keeping the CPython and JNI adapters cleanly isolated in their own crates and moving their runtime assets (`python.rs`, `rt.py`, `std.py`, `jni.rs`, `rt.kt`, `types.kt`, `FastNative.kt`) and packaging logic from `ffi/release/package.py` into each crate.

Non-goals: rewriting Python or Kotlin binding semantics or changing generated public APIs.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ give direct-FFI backends (`rust2-py`, `rust2-kt`) their own stable crates over `rust2-ir`, `rust2-c`, and `rust2-std` so each owns its CPython/JNI adapter, runtime, and packager on stable Rust.
Amended 2026-12-11 (maintainer, `/quest-plan` in `rust2`): ✅ place both as vertical slices at `ffi/py/` and `ffi/kt/` in the root stable workspace and port their `ffi/release/package.py` + `ffi/release/central.sh` packaging logic into Rust over `ffi/pack` (keeping only the minimal PEP 517 `backend.py` shim in Python inside `ffi/py/`).

- `ffi/py` (`rust2-py`) reads `api.json` + Cargo handoff (`rust2-ir`) and uses `rust2-c` for the generated `crate::{c_name}` glue functions ordinary Python methods call, while owning the CPython extension adapter (`ffi/runtime/python.rs` moved into `ffi/py`), `.py`/`.pyi` bindings, Python language/moq tests, and Rust wheel/sdist packaging over `ffi/pack` (plus the PEP 517 `backend.py` sdist shim).
- `ffi/kt` (`rust2-kt`) reads `api.json` + Cargo handoff (`rust2-ir`) and uses `rust2-c` for generated C layouts that JNI conversions rely on, while owning the JNI adapter (`ffi/runtime/jni.rs` moved into `ffi/kt`), Kotlin bindings, ProGuard rules, Kotlin language/moq tests, and Rust JAR/AAR/Maven packaging over `ffi/pack`.
- Both crates compile on stable Rust with zero `rustc_private`, run standalone (`rust2-py --api ...`, `rust2-kt --api ...`) and via the `rust2-ffi` umbrella CLI, and pass all existing differential and surface tests.

## Required

- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - provides stable `rust2-c` glue functions and C layouts used by Python and JNI adapters
