# [S] Measure and narrow ts CI coupling to ffi edits in sh/dispatch.sh

## Goal

Measure the `ts` CI lane's actual CPU on `ffi`-only PRs and stop running the entire `rust2-ts` translator test suite on `ffi/` edits in `sh/dispatch.sh:108-110` while keeping PR-time coverage of the `rust2-ffi` -> `rust2-ts` (`flate` / `@rust2/std`) boundary and staying 100% sound under `sh/coverage.py`'s file-read tracer.

Non-goals: letting breaking changes to `ffi/src/web.rs` or `@rust2/std` merge green and break nightly, dropping `rust2-wasm` + `rust2-ts` interop coverage, bypassing `sh/coverage.py`, or changing `rust2-ts`'s runtime behavior.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`, tightened in PR review):
- ✅ Measure how much CPU `scope[ts]` in `sh/dispatch.sh:108-110` spends on `ffi/`-only PRs, split a focused `flate` interop check out from the full `ts` translator suite so `ffi/` edits stop running unrelated `rust2-ts` tests, and derive every narrowed `sh/dispatch.sh` pattern from `sh/coverage.py`'s measured read set (keeping the focused interop check triggered by full `rust2-ffi` exporter build inputs until [ffi-split/js-bindings.md](/quest/m1/ffi-split/js-bindings.md) isolates the web backend from Python/Kotlin/Swift/Go/C++).

Implementation:
- **Measure first:** time `sh/dispatch.sh`'s `ts` lane on `ffi/`-only diffs (and break down `flate` WASM export + interop test vs the rest of `nightly/ts/tests`).
- **Split the focused `flate` interop check from full `ts`:**
  - Move `ffi/`-triggered coverage out of the full `ts` translator suite into a lightweight `ts-ffi-interop` check that runs only the `flate` WASM interop test (keeping the full `ts` suite triggered on `nightly/(ts|driver|extract)/` and `step/`).
  - Keep `ts-ffi-interop` triggered by the full `rust2-ffi` exporter build inputs traced by `sh/coverage.py` (including `ffi/src/` and `ffi/runtime/{std,rt}.ts`, `ffi/runtime/std.json`, `ffi/runtime/web.rs`, `ffi/c/`, `ffi/ir/`, `ffi/std/`) while `nightly/ts/tests/fixtures.rs` builds the monolithic `rust2-ffi` crate.
  - Once [ffi-split/js-bindings.md](/quest/m1/ffi-split/js-bindings.md) lands (or as a follow-up step once web exports no longer compile Python/Kotlin/Swift/Go/C++ modules), switch the `flate` step to build only the isolated web/C/IR/std crates and narrow `ts-ffi-interop`'s trigger to the exact `sh/coverage.py`-measured read set so non-web backend edits stop triggering even the focused interop check.
  - Verify `sh/coverage.py` and `sh/dispatch.sh` dry-runs pass cleanly with zero uncovered opened sources.
