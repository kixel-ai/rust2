# [S] Extend the ABI snapshot and Rust API checks at ABI 2

## Goal

Before a std release first publishes ABI 2 (`rust2-std` 0.2.0), fold `repr(i32)` discriminants and ABI constants into `abi.txt`, decide whether layout-affecting private fields belong in the snapshot, and add a Rust API semver check alongside it, leaving ABI 1 (`0.1.x`) untouched. Main already holds ABI 2 unreleased, and `ffi/release/std.py` refuses an `abi.txt` change only within an ABI crates.io holds, so the snapshot changes freely until then; after it, extending the snapshot takes ABI 3.

## Plan

Follow-up requested in [#1145](https://github.com/kixel-ai/rust2/pull/1145#issuecomment-7353674931), which froze the published ABI 1 snapshot and added value assertions separately in `ffi/tests/abi.rs`.

For ABI 2:

- Include wire-visible `repr(i32)` discriminants and ABI constants in `abi.txt`.
- Evaluate private fields: keep layout-affecting private fields on types that cross library boundaries by value, and exclude internals behind opaque handles.
- Add a Rust API semver check alongside the ABI check, comparing against the newest published patch on the same ABI line (as `ffi/release/std.py`'s ABI guard does, since main changes an unpublished version freely), with the feature and target combinations exposed to generated glue (not comparing ABI 2 to ABI 1 as patch-compatible).
- Cover a changed enum discriminant, a private layout change on an exposed type, and a Rust-only signature break that the binary ABI snapshot would miss.

## Closes

- [#1253](https://github.com/kixel-ai/rust2/issues/1253)
