# [S] Measure and narrow ts CI coupling to ffi edits in sh/dispatch.sh

## Goal

Measure the `ts` CI lane's actual CPU on `ffi`-only PRs and eliminate unnecessary full `ts` test runs triggered by unrelated `ffi/` edits in `sh/dispatch.sh:108-110` without sacrificing PR-time coverage of the `rust2-ffi` -> `rust2-ts` (`flate` / `@rust2/std`) boundary.

Non-goals: letting breaking changes to `ffi/src/web.rs` or `@rust2/std` merge green and break nightly, dropping `rust2-wasm` + `rust2-ts` interop coverage, or changing `rust2-ts`'s runtime behavior.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`, tightened in PR review):
- ✅ Measure how much CPU `scope[ts]` in `sh/dispatch.sh:108-110` spends on `ffi/`-only PRs, then narrow the `ffi -> ts` trigger so unrelated `ffi/` edits (such as Python/Kotlin/Swift/Go/C++ generators) stop running the full `ts` suite while preserving PR-time verification of the web/std boundary that `nightly/ts/tests/fixtures.rs`'s `flate` fixture actually consumes.

Implementation:
- **Measure first:** time `sh/dispatch.sh`'s `ts` lane on `ffi/`-only diffs (and break down `flate` WASM export vs the rest of `nightly/ts/tests`).
- **Narrow `scope[ts]` and split the interop smoke test:**
  - Restrict `ffi/` paths in `scope[ts]` (or a lightweight `ts-ffi-interop` sub-check) to the exact web/std/C-ABI boundary files `nightly/ts/tests/fixtures.rs`'s `flate` build reads (`ffi/src/web.rs`, `ffi/runtime/{std,rt}.ts`, `ffi/c/`, `ffi/ir/`, `ffi/std/`, `ffi/release/std.json` — and after [ffi-split](/quest/m1/ffi-split/README.md), only `rust2-js`/`rust2-wasm`/`rust2-c`/`rust2-ir`/`rust2-std`), excluding Python/Kotlin/Swift/Go/C++/Node-only backend edits.
  - Run only the focused `flate` interop test when only those `ffi/` boundary files change (rather than the entire `rust2-ts` translator suite), keeping the full `ts` suite triggered on `nightly/(ts|driver|extract)/` and `step/`.
  - Verify `sh/coverage.py` and `sh/dispatch.sh` dry-runs confirm Python/Kotlin/Swift/Go/C++ edits do not trigger `ts`, while `ffi/src/web.rs` / `@rust2/std` edits still run PR-time `flate` interop checks.
