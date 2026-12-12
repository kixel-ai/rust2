# [S] Export C-only std_ref entry points from C's library alone

## Goal

The entry points only C calls (each `<fn>_ref` twin, the std trait twins such as `<T>_clone_ref`, and `<prefix>_ref_bytes`) are compiled and exported only into the library C links. Today the glue exports them from every binding's library built under `rust2_ffi_c_abi`, about 3,900 extra symbols in moq's. Found in [PR #1515](https://github.com/kixel-ai/rust2/pull/1515).

## Plan

- Gate them in `ffi/src/glue.rs`, as the `kotlin`, `python`, and `node` features gate what only their binding calls, so a C++, Go, or Swift build omits them, and keep `<T>_as_ref`/`<T>_as_mut`, which are header inlines.
- Check how `ffi/release/package.py` builds the C and C++ libraries first: if one library serves both, gate per package rather than per build.
- Measure moq's exported symbol count and library size before and after for each binding, and record both in the PR.

## Related

- [c-and-c-bindings](/quest/m1/ffi-split/c-and-c-bindings.md) - splits the C-ABI backends, after which the gate may move into `rust2-c`
