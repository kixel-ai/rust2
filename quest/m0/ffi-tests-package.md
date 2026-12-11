# [M] Move rust2-ffi's and rust2-ts's integration tests into their own packages

## Goal

A code edit to `rust2-ffi` stops recompiling its `fixtures`, `runtime`, and `loom` integration tests, and one to `rust2-ts` its `fixtures` and `runtime` tests. Cargo passes every integration test `--extern` for its package's library and normal dependencies, so since [kixel-ai/rust2#1580](https://github.com/kixel-ai/rust2/pull/1580) moved each driver into its `src/lib.rs`, each such edit adds 23–37 s CPU (about 15–22 s on the critical path, mostly `fixtures`) to `rust2-ffi`'s `cargo test`, and a few seconds to `rust2-ts`'s.

Decided 2026-12-11 (maintainer): widen the scope from `rust2-ffi` to `rust2-ts` too, whose `ts/tests` recompile on every `ts/src` edit the same way.

## Plan

- Make `ffi/tests` and `ts/tests` test-only workspace packages, `rust2-ffi-tests` and `rust2-ts-tests`, in place, with no dependency on their driver's crates, keeping each test's behavior and `Step` stamps unchanged: the tests keep their driver's directory and scratch (`target/tmp/rust2-ffi`, `target/tmp/rust2-ts`), and `rust2-ffi-tests` keeps `rust2-ffi`'s dev `opt-level = 3`.
- A test package gets no `CARGO_BIN_EXE_<driver>`, and a cargo artifact dependency on the driver would be fingerprinted, bringing the recompile back (besides being unstable). So the tests build their driver with `cargo build --bin <driver> --message-format=json-render-diagnostics`, as `ffi/justfile`'s exporter does, once a run through `step::once`, in the tests' profile, target directory, and environment, and fail every test with cargo's errors when it does not build; nothing guesses the binary's path, so no test runs a stale one.
- Point `.config/nextest.toml`'s package filters, `ffi/justfile`'s `--test fixtures` recipes, and `ts/justfile`'s check, test, and fix at the new packages.
- `[lib] doctest = false` beside each driver's `[[bin]]`, as none of their libraries has doc examples.
- Verify with a rerunnable per-edit measurement: a one-character string edit in `ffi/src/cli.rs` and in `ts/src/cli.rs`, then `cargo test --no-run -v` for the driver plus its test package (and, after, `cargo build --bin` of the driver the tests now build), showing no integration-test recompile, with CPU and wall time.
