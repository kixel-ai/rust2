# [S] Scheduled CI on main passes every run

## Goal

Every job of rust2's scheduled workflows on `main` (`nightly.yml` and `valgrind.yml`) passes on every run, so a red run means a new break. Each red job is fixed at its root cause or deliberately removed: there is no quarantine list. Non-goals: making the suites faster or cheaper, and the schedule itself.

## Plan

Decided 2026-11-30 and 2026-12-01 (maintainer): every red scheduled workflow or job is fixed or deliberately removed; releases do not wait on a green nightly, and this epic works on today's schedules independent of paused [nightly-batch](/quest/m3/nightly-batch.md).

No known failures remain. Verify both scheduled workflows on `main` after the [MSVC rebuild](https://github.com/kixel-ai/rust2/pull/1719), [Valgrind](https://github.com/kixel-ai/rust2/pull/1767) and [bindgen](https://github.com/kixel-ai/rust2/pull/1768) fixes land.

The `nix.kixel.quest` downloads that answered a resumed `Range` request with 200 ([kixel-ai/quest#1625](https://github.com/kixel-ai/quest/issues/1625), moved from [kixel-ai/dotfiles#736](https://github.com/kixel-ai/dotfiles/issues/736), both closed) last failed a job on 2026-12-09: the two NARs that failed then answer 206 as of 2026-12-11.

Each quest reproduces its failure before fixing it on a host of its platform and validates the fix the same way. The epic finishes when scheduled runs on `main` pass every job of both `nightly.yml` and `valgrind.yml`. Leave [#1222](https://github.com/kixel-ai/rust2/issues/1222) for Nightly's Report job to close automatically (check Valgrind's run separately).

## Closes

- [#1222](https://github.com/kixel-ai/rust2/issues/1222)
