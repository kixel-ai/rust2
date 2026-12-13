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
