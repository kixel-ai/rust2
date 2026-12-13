# [M] Let FFI fixture tests wait only for the artifacts they use

## Goal

Shorten the FFI fixture suite after an exporter edit and when running one binding's tests.
In [the driver refactor](https://github.com/kixel-ai/rust2/pull/1718), nextest marked 32
FFI tests slow during a 134-second Linux run. In [fixtures.rs](/ffi/tests/fixtures.rs),
even `api_python` waits for `api()` to build the Kotlin/C library and run four Rust examples,
and `api_exports` waits for the Python extension it never loads.

## Plan

Measure cold and warm `just ffi test` and individual binding runs, separating time spent
waiting for shared steps from work each test does. Split the shared export, Python extension,
native library and reference example outputs into independently reusable steps where that
reduces the measured wait. Keep the separate feature builds, cross-process sharing and native
differential checks. Verify isolated tests from empty scratch and the full suite, and measure
again after editing the exporter. Keep nextest's slow threshold unchanged.

Decided 2026-12-13 (maintainer, /quest-run): start only after [ffi-surface-setup](/quest/m0/ffi-surface-setup.md) lands its shared export step, then build on it rather than redo it. A pre-start advisor also found three gaps this quest now covers:

- `shapes::build()` in [shapes.rs](/ffi/tests/fixtures/shapes.rs) repeats `api()`'s monolithic setup, so the seven `shapes::gate` tests wait on the Python extension and the Kotlin/C glue together. Split it into the same reusable steps.
- `api_kotlin` runs the `returns` example in `examples_dir()` without `--features doubled`, while `api()` runs its examples with it and Kotlin loads the library built with `doubled` (`API_CARGO`). Run every example under that one feature set so native outputs match the library under test. Measure whether the mismatch also forces recompiles before claiming a speedup from it.
- Route every caller that needs only the export (such as `transcript()`, `web()`, `node_dir()` and `two_exports_share_std`) to the shared export step. Keep every shared `Step` behind a `Tests::once` lock, and keep today's nesting, in which a downstream step's init calls its upstream steps and no upstream init calls a downstream one.

## Required

- [Export the api fixture for surface checks](/quest/m0/ffi-surface-setup.md) - its shared export step is the first split this quest extends
