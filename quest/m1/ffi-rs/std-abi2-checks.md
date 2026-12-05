# [S] Extend the ABI snapshot and Rust API checks at ABI 2

## Goal

Before a promotion carries `rust2-std`'s ABI 2 to the `release` branch, fold `repr(i32)` discriminants and ABI constants into `abi.txt`, decide whether layout-affecting private fields belong in the snapshot, and add a Rust API semver check alongside it, leaving ABI 1 (`0.1.0`) untouched.

## Plan

Follow-up requested in [#1145](https://github.com/kixel-ai/rust2/pull/1145#issuecomment-7353674931), which froze the published ABI 1 snapshot and added value assertions separately in `ffi/tests/abi.rs`.

Decided 2026-12-05 (agent, maintainer-authorized `/quest-plan` of [release cutting](/quest/m1/release-branch/README.md)): ✅ move from m3 to m1 and start once ABI 2 is on `main`, since `abi.txt` can't change within an ABI the `release` branch holds, so these checks must land before the first cut holding ABI 2 (rejected: staying parked in m3 until ABI 2 is released, after which the snapshot is frozen without them).

At ABI 2:

- Include wire-visible `repr(i32)` discriminants and ABI constants in `abi.txt`.
- Evaluate private fields: keep layout-affecting private fields on types that cross library boundaries by value, and exclude internals behind opaque handles.
- Add a Rust API semver check alongside the ABI check, comparing against the version on the same ABI line that is released (the one `release` holds, once [the freeze](/quest/m1/release-branch/freeze.md) lands; until then, the newest published patch, as `ffi/release/std.py`'s ABI guard does), with the feature and target combinations exposed to generated glue (not comparing ABI 2 to ABI 1 as patch-compatible).
- Cover a changed enum discriminant, a private layout change on an exposed type, and a Rust-only signature break that the binary ABI snapshot would miss.

## Required

- [Cross std values between two exports' WebAssembly instances](/quest/m1/ffi-rs/std-web-instances.md) - lands ABI 2 on `main` ([#1358](https://github.com/kixel-ai/rust2/pull/1358))

## Closes

- [#1253](https://github.com/kixel-ai/rust2/issues/1253)
