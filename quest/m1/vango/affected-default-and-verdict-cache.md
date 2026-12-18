# [M] Cache local vango verdicts by reached functions and fixtures

## Goal

Reuse passing cases across edits and branch switches without replaying a stale pass. [PR 1950](https://github.com/kixel-ai/rust2/pull/1950) ships default-on local selection with `--all-tests` for full runs. Keep CI, trusted sockets and full runs outside per-case replay.

## Plan

Decided 2026-12-16 (afk, /quest-afk): Ship selection separately and wait for [safe instrumented splicing](https://github.com/kixel-ai/rust2/issues/1951). A second normally linked instrumented build raised default-feature CPU by 19.1% on the moq-net repeat.

Decided 2026-12-17 (afk, /quest-afk): Require the dirty coverage quest here so a missing or inconclusive mapping cannot enable local verdict reuse. Keep ordinary selection if coverage fails equivalence or costs more CPU than it saves.

Use the proven instrumented splice to observe dirty definitions in the cached clean SanCov executable. Run only the selected cases under instrumentation. If splicing is unavailable or observations are incomplete, keep ordinary selection and eligible batch replay. An optional cache write must never fail a passing test.

Key each passing verdict by case identity, the pristine executable, every symbol actually reached by that execution, traced fixtures and the native, dylib, environment, CPU, preload and sandbox inputs. Use only the local or agent namespace. Never cache failures, fallback targets or runs with uninstrumented subprocesses.

Verify replay across independent edits and branch switches. Change `fn_a` to call `fn_b`, cache a pass, then break `fn_b` and require a failure. Clean coverage alone would miss the newly reached callee. Cover moved source locations, changed fixtures and isolation from trusted CI. Compare CPU and retired instructions across edits on [moq-net](/bench/build/README.md#affected-tests).

## Hosts

- linux - relies on Linux `sancov` unified-ELF coverage indexing and sandboxed test tracing

## Required

- [Collect exact dirty coverage](/quest/m1/vango/dirty-coverage.md) - prove the dirty guard-to-PC mapping and reached sets before caching per-case passes

## Related

- [Replay trusted merge-queue verdicts and pre-warm disjoint merge groups via vangod](/quest/m1/vango/queue-verdict-reuse.md) - keeps merge-queue CI strictly on full-target `trusted-ci` verdicts
- [Unify vango and vango-shim into a drop-in cargo PATH shim](/quest/m1/vango/cargo-shim.md) - delivers default-on affected tests automatically to agents running `cargo test`
