# [M] Fix parallel rust2-ts fixture 600s timeouts under host load

## Goal

Diagnose why `rust2-ts::fixtures` (`bind`, `bindgen`, `crates`, `lang::panics`) hits nextest's 600-second timeout during full `just ts test` and `just ci` runs on a loaded host and eliminate the root bottleneck so the full suite passes reliably well within the 600-second bound without dropping test coverage. Non-goals: raising `.config/nextest.toml`'s 600-second timeout, cutting differential case counts, or disabling `mbx`.

## Plan

- Observed on `HEAD` (`81e1a8cc`, which includes both [PR #1398](https://github.com/kixel-ai/rust2/pull/1398) and [PR #1361](https://github.com/kixel-ai/rust2/pull/1361)): running `bind`, `bindgen`, `crates`, and `lang::panics` together passed in ~54s cold (plus 10s build) and under 20s warm, so `#1398` is not a standalone regression in those four tests.
- Structural suspect in `ts/tests/fixtures.rs`: `driver_at` (line 83) sets `CARGO_TARGET_DIR` to `scratch().join(build)`, where most callers (`translate` at line 142 and negative cases) share `"build"` (while `bind`'s census uses `"census"` at line 1185), and `native` (line 401) shares `scratch().join("wasm")` across all 120 parallel nextest tests. In addition, `remap_flags()` (lines 99 to 105) holds a process-local `OnceLock`, so each nextest process runs a workspace-wide `cargo fetch --locked` against `~/.cargo` before its first translation or native build. Even idle, `just ts test` takes ~182s warm, and these four tests each execute 4 to 5 sequential Cargo runs plus `tsc` and multi-thousand-case `node --single-threaded differential.ts` runs, pushing them past 600s under multi-agent load (seen on [PR #1319](https://github.com/kixel-ai/rust2/pull/1319), [PR #1459](https://github.com/kixel-ai/rust2/pull/1459), and [PR #1463](https://github.com/kixel-ai/rust2/pull/1463)).
- Profile a full parallel `just ts test` run first, timing per-process `cargo fetch` / registry-lock wait separately from shared target-dir lock wait (`build` and `wasm`), `mbx` admission wait, compile/translation time, `tsc` time, and differential JS time before changing the harness.
- Fix the measured bottleneck (such as pre-building shared workspace/wasm artifacts once, isolating target dirs where lock contention dominates, or splitting multi-phase fixtures like `bind`, `bindgen`, `crates`, and `lang::panics` into separate tests without dropping cases), keeping `.config/nextest.toml`'s 600-second `terminate-after` bound and standalone controls intact.

## Closes

- [#1472](https://github.com/kixel-ai/rust2/issues/1472)

## Related

- [Avoid mbx scheduler starvation on rust2-ffi step::once](/quest/m0/ffi-step-once-mbx.md) - parallel nextest/scheduler contention in `rust2-ffi`
