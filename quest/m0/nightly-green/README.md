# [M] Scheduled CI on main passes every run

## Goal

Every job of rust2's scheduled workflows on `main` (`nightly.yml` and `valgrind.yml`) passes on every run, so a red run means a new break. Each red job is fixed at its root cause or deliberately removed: there is no quarantine list. Non-goals: making the suites faster or cheaper, and the schedule itself.

## Plan

Decided 2026-12-16 (afk, /quest-afk): keep the remaining scheduled-run verification as a medium quest after the last child finishes.

Decided 2026-11-30 and 2026-12-01 (maintainer): every red scheduled workflow or job is fixed or deliberately removed; releases do not wait on a green nightly, and this epic works on today's schedules independent of [nightly-batch](/quest/m3/nightly-batch.md), which waits for the first fully green nightly.

[The December 21 Nightly](https://github.com/kixel-ai/rust2/actions/runs/50835384612) failed 16 jobs on `6b790b2f3`. The child quests own every cause except these:

- **Bench the bindings** (`ffi-bench`) was deliberately removed from `nightly.yml` (ungated informational arm64 wall-time job; `#1695` / `#1872` remains tracked for `valgrind.yml` via `quest/m0/swole-sim-cutover.md`).
- **Web binding in browsers** fails because WebKit cannot decode VP8 in the bench shell ([#2006](https://github.com/kixel-ai/rust2/issues/2006)).
- **Binding packages / moq stand-in / android** got a corrupt NDK archive from Google. Act only if it recurs.

The Windows package, Go and driver jobs, MSVC C++, and the sanitizers and Miri passed in that run. `valgrind.yml` still fails every scheduled run, so read its latest log before the final verification.

Each quest reproduces its failure before fixing it on a host of its platform and validates the fix the same way. The epic finishes when scheduled runs on `main` pass every job of both `nightly.yml` and `valgrind.yml`. Leave [#1222](https://github.com/kixel-ai/rust2/issues/1222) for Nightly's Report job to close automatically (check Valgrind's run separately).

## Closes

- [#1222](https://github.com/kixel-ai/rust2/issues/1222)
