# [M] Move rust2-ffi's integration tests into their own package

## Goal

A code edit to `rust2-ffi` stops recompiling its `fixtures`, `runtime`, and `loom` integration tests. Cargo passes every integration test `--extern` for its package's library and normal dependencies, so since [kixel-ai/rust2#1580](https://github.com/kixel-ai/rust2/pull/1580) moved the driver into `ffi/src/lib.rs`, each such edit adds 23–37 s CPU (about 15–22 s on the critical path, mostly `fixtures`) to `cargo test`.

## Plan

- Move `ffi/tests` into a test-only workspace package with no dependency on `rust2-ffi`, keeping each test's behavior and `Step` stamps unchanged.
- `fixtures` loses `env!("CARGO_BIN_EXE_rust2-ffi")` across packages (artifact dependencies are unstable), so it finds the `rust2-ffi` binary beside its test executable in the target profile directory, failing loudly when absent; `just ffi test` and the merge queue build the binary first.
- Verify with the PR's per-edit measurement: a one-character string edit in `ffi/src/cli.rs`, then `cargo test --no-run -v -p rust2-ffi` plus the new package, showing no integration-test recompile in `mbx analyze`.

## Required

- [Audit ffi stamp invalidations and batch compatible foreign VM launches](/quest/m0/ffi-test-stamps-and-vm-batching.md) - its in-flight PR rewrites `ffi/tests`, which this moves
