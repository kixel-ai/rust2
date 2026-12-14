# [S] Convert values holding handles into C std_refs by reserve-then-commit

## Goal

A list or record holding object handles converts into a Rust-owned value-node `std_ref` by an explicit consuming conversion that moves each handle in, checking every handle before moving any by the runtime's reserve-then-commit pattern, so a failed one leaves every live handle usable. A failed and a successful conversion are differentially tested against native Rust in `ffi/fixtures/api`.

Non-goals: any non-C binding's surface (each migrates in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)), and cloning `Clone` handles implicitly.

## Plan

Split out of the finished `references` quest by the maintainer's decision on [PR #1717](https://github.com/kixel-ai/rust2/pull/1717#issuecomment-7674029534). Round 4 of [ffi-refs](/quest/m1/ffi-refs/README.md) settled that such a value converts by a consuming conversion, while `.as_ref()` copies only values holding no handle, and the [spike](/bench/ffi/refs.md) left what a failed conversion leaves open.

- Reuse `rt::Object::reserve_ending`'s reserve-then-commit shape: reserve every handle, and commit their moves only once all succeeded, releasing the reservations otherwise.
- Update `ffi/README.md` and the `surface/` snapshots.

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value node a converted list or record lives in
