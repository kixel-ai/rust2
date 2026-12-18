# [M] Scheduled CI on main passes every run

## Goal

Every job of rust2's scheduled workflows on `main` (`nightly.yml` and `valgrind.yml`) passes on every run, so a red run means a new break. Each red job is fixed at its root cause or deliberately removed: there is no quarantine list. Non-goals: making the suites faster or cheaper, and the schedule itself.

## Plan

Decided 2026-12-16 (afk, /quest-afk): keep the remaining scheduled-run verification as a medium quest after the last child finishes.

Decided 2026-11-30 and 2026-12-01 (maintainer): every red scheduled workflow or job is fixed or deliberately removed; releases do not wait on a green nightly, and this epic works on today's schedules independent of paused [nightly-batch](/quest/m3/nightly-batch.md).

Decided 2026-12-16 (afk, /quest-afk): verify the [Windows GNU Go fix](https://github.com/kixel-ai/rust2/pull/1956) on a scheduled commit containing it and check every Vango test marked `userns` in `sh/dispatch.sh` (thirteen after separating selection modes and finalizers from reindexing).

[December 16 Nightly](https://github.com/kixel-ai/rust2/actions/runs/49857539697) predates the Go fix. Both Windows package builds failed on native library agreement and skipped their consumers. [FFI coverage](https://github.com/kixel-ai/rust2/actions/runs/49857539697/job/153633213316) passed under strace, including `api_go` in 228 seconds. [Vango coverage](https://github.com/kixel-ai/rust2/actions/runs/49857539697/job/153633212969) passed the four affected-test cases before `native_link::external_archive` failed comparing the warm leaf rlib. Verify the whole shard on Ubuntu without refusals or dispatch gaps.

Recheck package, driver, interop and ts dispatch coverage. Investigate the Windows [driver failures](https://github.com/kixel-ai/rust2/issues/1957), Apple and MSVC C++ toolchain installation, the `api_valgrind` leak in `Moor::new`, the ts package build's mismatched crate metadata, and the Android API 28 benchmark timeout. Both Bench the bindings and [Valgrind Count](https://github.com/kixel-ai/rust2/actions/runs/49871046565) rejected Python during benchmark setup. The [SwoleSim PR](https://github.com/kixel-ai/rust2/pull/1872) includes a fix.

Each quest reproduces its failure before fixing it on a host of its platform and validates the fix the same way. The epic finishes when scheduled runs on `main` pass every job of both `nightly.yml` and `valgrind.yml`. Leave [#1222](https://github.com/kixel-ai/rust2/issues/1222) for Nightly's Report job to close automatically (check Valgrind's run separately).

## Closes

- [#1222](https://github.com/kixel-ai/rust2/issues/1222)
