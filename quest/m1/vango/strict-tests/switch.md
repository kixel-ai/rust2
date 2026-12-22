# [M] Switch the test recipes from nextest to Vango

## Goal

`moq` and `rust2` run their default tests with plain `vango test` locally, in the merge queue and nightly. Ignored tests run under stock `cargo test -- --ignored`. nextest, [Swole test](https://github.com/kixel-ai/swole/issues/294), `--no-sandbox` and `--real-time` are gone.

## Plan

Follow the [epic's decisions](/quest/m1/vango/strict-tests/README.md).

1. **Compare once more**: run both full suites under nextest and default `vango test` on Linux and macOS, with no package exceptions, `--no-sandbox` or `--real-time`, and fix what differs. Tests written since the rewrites may fail. Vango also runs doctests, so compare those with `cargo test --doc`.
2. **Switch rust2**, both workspaces: `sh/dispatch.sh`, `sh/coverage.py`, `xtask/src/` (`ffi`, `main`, `project`, `ts`, `toolchain`, `bench/build`), `.github/workflows/{nightly,bindings-test}.yml`, and delete the root, `nightly/` and `xtask/` copies of `.config/nextest.toml`.
3. **Switch moq** in a companion PR: `rs/justfile`, `sh/rs/`, `sh/dispatch.sh`, `sh/gh/nightly.sh` and `.config/nextest.toml`.
4. **Replace what nextest's config does.** Vango has no test groups, so run what must not overlap (moq's `io_uring`, V4L2, NVENC and socket benchmark tests) as separate invocations with their own `--jobs`. Read Vango's JUnit file where a default run reads nextest's.
5. **Run ignored tests with `cargo test -- --ignored`**, in both repositories' nightlies and recipes. They need a GPU, camera, phone, browser, network or real time, which strict Vango denies. Tests then share a process and have no limit but the job's, so name the tests each command runs, run one that needs its own process alone, and pass `--test-threads=1` to measurements. Give the job a timeout that fits. moq's `sh/gh/nightly.sh` reads each measurement from nextest's JUnit file, so read the printed tables instead, and keep failing when a named test did not run.
6. **Allow user namespaces** on every hosted Linux job that runs tests. Today `.github/workflows/nightly.yml` lifts Ubuntu's restriction only for its `vango` coverage shard and one other job. On a developer host that denies them, Vango names the setting to change, since there is no flag left to suggest.
7. **Retire Swole test** and its callers.
8. **Delete `--no-sandbox` and `--real-time`** with their last callers: Vango's own tests and `bench/build/vango-lib.sh`, whose tokio and quinn suites keep only their build timings.

Windows has not been compared, and Vango has no sandbox or test clock there. Compare its suites too before deleting nextest's config.

Report wall and CPU time for both suites before and after.

## Waiting

- moq-dev/moq: every quest in [`quest/0.22.0/strict-tests/`](https://github.com/moq-dev/moq/tree/main/quest/0.22.0/strict-tests) has landed; the directory is gone from moq's `main` once they have

## Required

- [Build the ffi fixtures before their tests run](/quest/m1/vango/strict-tests/ffi-fixtures.md) - the slowest rust2 tests
- [Rewrite rust2's other tests for strict Vango](/quest/m1/vango/strict-tests/rust2-suite.md) - the rest of rust2's suites
- [Run Vango inside its own Linux sandbox](/quest/m1/vango/strict-tests/vango-sandbox.md) - Vango's own tests
- [Stop only the programs Vango built when they sleep](/quest/m1/vango/strict-tests/unfit-tests.md) - tests that run the JVM, Cargo or FFmpeg
