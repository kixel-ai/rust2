# [M] Measure the overlay's expansion check on every crate and drop the pre-expansion scanner

## Goal

`vango-driver`'s `test` mode decides whether an overlay is sound twice: a pre-expansion scanner in [`overlay.rs`](/nightly/driver/vango/src/overlay.rs) (`inert`, `check_attr`, `scan`, `Scanner`, `cfg_test_in`, and helpers, about 250 lines) refuses `cfg(test)` reads it can see in source, and the [expansion check](/nightly/driver/vango/src/expansion.rs) compares each library item's expanded form under `cfg(test)` against the `lib` compile's, but only when the library ran `include!` or a macro from a crate besides `std`, `core`, and `alloc`. Measure what running the expansion check on every eligible crate costs; if it is cheap, run it unconditionally and delete the scanner, so one check after expansion decides soundness instead of a source scan that review rounds kept finding gaps in.

## Plan

- Measure with [`bench/build/vango-dedup.sh`](/bench/build/vango-dedup.sh), alternating the check forced on against the current trigger, in compile CPU-s of the unit-test unit and of library plus unit tests.
- Measure both halves on the crates that pay them:
  - The `lib` side, writing expansion hashes, on `rust2-ffi` and `rust2-ts`, which compile through the driver in normal builds. `rust2-ir`, the PR's measured crate, gets the overlay only through the benchmark script, so it alone does not show the cost a normal build pays.
  - The `test` side, the expansion-only pass, on a crate whose test graph also builds its library, so `dedup::overlays` picks it, such as `rust2-driver-launch` (its doctests build the library). `rust2-ffi` and `rust2-ts` disable doctests and integration tests and no workspace test depends on their library, so their unit tests stay on stock `--test`. Confirm the pick with `vango test -v`.
- If the check costs within noise, write expansion hashes from every `lib` compile, run the expansion-only pass on every overlay, delete the scanner, and keep each refusal fixture in [`tests/overlay.rs`](/nightly/driver/vango/tests/overlay.rs) passing through the check alone. Otherwise record the numbers here and keep the scanner as the cheap path.

## Related

- [Dual-entry bins and optimized libraries](/quest/m2/vango-dedup-lib-test.md) - extends the same overlay; dual-entry bins reuse its `cfg(test)` decision
