# [M] Let FFI fixture tests wait only for the artifacts they use

## Goal

Shorten the FFI fixture suite after an exporter edit and when running one binding's tests.
In [the driver refactor](https://github.com/kixel-ai/rust2/pull/1718), nextest marked 32
FFI tests slow during a 134-second Linux run. In [fixtures.rs](/ffi/tests/fixtures.rs),
`api_python` waits for `api()` to build the Kotlin/C library and run all five Rust examples,
and `api_exports` waits for the Python extension it never loads. The seven bindings in
[shapes.rs](/ffi/tests/fixtures/shapes.rs) also queue behind one shared build per crate.

## Plan

Decided 2026-12-13 (maintainer, /quest-run): Build on the separate surface quest's `api_export()`
step. Leave the export refactor in its own PR. Split `api()` into independently
requested steps shared across nextest processes via `TESTS.once`. Keep `glue-python` and
`glue` (`kotlin,c`) in separate targets. Retain one shared export on `x86_64-unknown-linux-gnu` and the
explicit Linux surface target elsewhere.

- Get the shared export directly for `api_surface` on that host, `api_py_types`, `api_kotlin_android_classes`,
  `api_miri`, `sanitized_glue`, `transcript_loop_scope`, `transcript_refusals`, `web()` and `node_dir()`.
  Remove indirect waits through `transcript()` (including `android_kotlin` via `kotlin_transcript`)
  and `c_transcript()`. Use the export alone for `two_exports_share_std` (C++ `-c`) and
  `two_exports_share_std_swift` (module typecheck). Neither links the host library.
- Separate `wasm_transcript()` and web type checks from runtime setup. `web_instances` and
  `api_web_protocol` need no reference run or unrelated `tsc` / `deno check`. Keep their own
  checks and full-suite coverage. Split `web_wasm()` from `web_dir()` if measured waits justify it.
- When `go_target() != host()` on Windows, share one `api_go_staticlib()` build of `glue-go`
  via `TESTS.once` from the export alone. Avoid repeated unlocked builds and waiting for MSVC
  glue in `api_go` and `api_go_protocol`. Reuse the host library when the targets match.

Decided 2026-12-13 (maintainer, /quest-run): Cache each Rust reference with [`Step`](/step/src/lib.rs)
under its own `TESTS.once` lock. Locks alone still rerun Cargo and contend on `examples_dir()`
between runs. Cover `transcript`, `payloads`, `outputs`, `byte_fields`, `refs`, Kotlin's `returns`
and the WASI `wasm_transcript`. Key on fixture workspace inputs, including path dependencies,
manifests and lockfile, with each example's actual features, toolchain, target and runner.
Exporter-only edits must replay the results without invoking Cargo for those examples.

Decided 2026-12-13 (maintainer, /quest-run): Include `shapes::build()` in the split. For
`gated()` and each nightly `sampled(k)`, share the emitted crate and seed across languages.
Move the host transcript out of `emit()`. Give export, `glue-python`, `glue` (`kotlin,c`),
`glue-web` and host and WASI reference transcripts independent `TESTS.once` steps per crate.
Web skips the host transcript, Python extension and Kotlin/C library. Python skips the Kotlin/C build.

Decided 2026-12-13 (maintainer, /quest-run): `api_kotlin` runs the `returns` example in
`examples_dir()` without `--features doubled`, while `api()` runs its examples with it and Kotlin
loads the library built with `doubled` (`API_CARGO`). Run every example under that one feature set
so native outputs match the library under test. Measure whether the mismatch also forces recompiles
before claiming a speedup from it. Keep every shared `Step` behind a `Tests::once` lock, and keep
today's nesting, in which a downstream step's init calls its upstream steps and no upstream init
calls a downstream one.

Measure cold and warm `just ffi test`, isolated bindings and `shapes::gate::*` before and
after the split and after an exporter edit. Separate shared waits from test work. Verify isolated
runs from empty scratch, the full suite and nightly shapes against native Rust. Check that
fixture edits invalidate affected references and `api_surface` alone builds no consumers and
still detects a changed declaration. Keep nextest's slow threshold unchanged.

## Required

- [Export the api fixture for surface checks](/quest/m0/ffi-surface-setup.md) - supplies the shared `api_export()` step
