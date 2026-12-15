# [S] Scheduled CI on main passes every run

## Goal

Every job of rust2's scheduled workflows on `main` (`nightly.yml` and `valgrind.yml`) passes on every run, so a red run means a new break. Each red job is fixed at its root cause or deliberately removed: there is no quarantine list. Non-goals: making the suites faster or cheaper, and the schedule itself.

## Plan

Decided 2026-11-30 and 2026-12-01 (maintainer): every red scheduled workflow or job is fixed or deliberately removed; releases do not wait on a green nightly, and this epic works on today's schedules independent of paused [nightly-batch](/quest/m3/nightly-batch.md).

Recheck [Nightly on 2026-12-13](https://github.com/kixel-ai/rust2/actions/runs/49168141962) on current `main`. The [MSVC rebuild](https://github.com/kixel-ai/rust2/pull/1719), [Valgrind](https://github.com/kixel-ai/rust2/pull/1767), [bindgen](https://github.com/kixel-ai/rust2/pull/1768), [web clock](https://github.com/kixel-ai/rust2/pull/1825), [Windows nextest installation](https://github.com/kixel-ai/rust2/pull/1808) and [Linux fixture contention](https://github.com/kixel-ai/rust2/pull/1816) changes landed afterward. Check that `api_go` completes under strace, where it timed out after 600 seconds.

On Windows, reproduce the [api fixture](https://github.com/kixel-ai/rust2/actions/runs/49168141962/job/151255555223) and [moq stand-in](https://github.com/kixel-ai/rust2/actions/runs/49168141962/job/151256441105) package builds. For `x86_64-pc-windows-gnu`, both generated Go link lines ended in an extra `-lsynchronization` absent from rustc's `--print=native-static-libs`. Compare the toolchains and native libraries seen by [extraction](/nightly/extract/src/collect.rs) and [the static library build](/ffi/release/package.py). Keep the exact link check and verify both builds and their consumers. The MSVC archive fix covers a different target.

Verify [Vango under strace](https://github.com/kixel-ai/rust2/actions/runs/49168141962/job/151252381381) on the Ubuntu runner. The mount test got `EPERM`. [Dispatch now detects denied user namespaces](https://github.com/kixel-ai/rust2/pull/1766), but a refusal exits 3 and [coverage](/sh/coverage.py) treats every nonzero exit as a failure. Verify the runner can exercise the mount tests and the dispatch map together.

The `nix.kixel.quest` downloads that answered a resumed `Range` request with 200 ([kixel-ai/quest#1625](https://github.com/kixel-ai/quest/issues/1625), moved from [kixel-ai/dotfiles#736](https://github.com/kixel-ai/dotfiles/issues/736), both closed) last failed a job on 2026-12-09: the two NARs that failed then answer 206 as of 2026-12-11.

Each quest reproduces its failure before fixing it on a host of its platform and validates the fix the same way. The epic finishes when scheduled runs on `main` pass every job of both `nightly.yml` and `valgrind.yml`. Leave [#1222](https://github.com/kixel-ai/rust2/issues/1222) for Nightly's Report job to close automatically (check Valgrind's run separately).

## Closes

- [#1222](https://github.com/kixel-ai/rust2/issues/1222)
