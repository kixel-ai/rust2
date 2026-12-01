# [S] Run the scheduled suites as one 6-hourly batch, and release only nightly-green commits

## Goal

rust2 adopts kixel-ai/quest's shared nightly batch and nightly-green check
([kixel-ai/quest#1150](https://github.com/kixel-ai/quest/pull/1150), its
`quest/m0/ci/nightly-batch.md`):

- **One entry workflow, every 6 h:** `nightly.yml` runs on a 6-hourly schedule and calls the
  repository's other scheduled suite, `valgrind.yml`, as a reusable workflow, so both test
  the same commit. Its batch step cancels its own run when the newest scheduled run that
  tested something already tested the current `main` commit; otherwise it tests the commits
  since then and writes that range to the job summary.
- **Release only nightly-green commits:** every release path (release-plz, a tag, a
  dispatch, a cron cut, or a `release` promotion) publishes only a `main` commit whose
  entry-workflow tests ran and passed.

## Plan

Decided 2026-11-30 (maintainer, cross-repo CI plan in kixel-ai/dotfiles and `/quest-plan` of
[kixel-ai/quest#1150](https://github.com/kixel-ai/quest/pull/1150)):

- ✅ A 6 h cadence for every repository now, red nightlies included (rejected: moving each
  repository only once its nightly is green; waiting for Kixel Quest's own coalescing).
- ✅ A red nightly blocks release until it is fixed, with no quarantine list (rejected: a
  list of known-red jobs that release ignores).
- ✅ Ship only nightly-green `main` commits on every release path (rejected: gating some
  paths only).

Guidance:

- `valgrind.yml` gains `workflow_call` and loses its own `schedule`. Keep its
  `workflow_dispatch` and `benchmarks` input, which Kixel Quest's bisect dispatches; quest's
  batch counts only `schedule` runs of the entry workflow, so those dispatches hide no
  commit. Fold Valgrind's `kixel-metrics` artifact into the entry run where Kixel Quest reads
  it, and check that Kixel Quest still finds it there.
- `nightly.yml`'s `concurrency` becomes one group per workflow on `main` with
  `cancel-in-progress: false`, as quest's guidance asks, so a run longer than 6 h coalesces
  rather than being cancelled. The Report job's `needs` gains the Valgrind call.
- Only the batch job gets `actions: write`; every test job keeps read-only permissions.
- Release paths here today: none publish yet. The first are rust2-std's crates.io release
  ([std-publish](/quest/m1/ffi-rs/std-publish.md), open as
  [#1145](https://github.com/kixel-ai/rust2/pull/1145)) and the shared std binding packages
  ([std-packages](/quest/m1/ffi-rs/std-packages/README.md)). Whichever of this quest and
  those lands second adds quest's nightly-green check to their publish workflows, so a
  dispatch on a red commit fails and a cron cut picks the newest green one. With the nightly
  red, no release can publish until [the nightly-green epic](/quest/m0/nightly-green/README.md)
  is done; that is the decided trade.
- A `continue-on-error` job, such as the "Newest nightly" canary while
  [its decision](/quest/m0/nightly-green/canary.md) is open, must not count as a pass or a
  failure in the nightly-green check. Check how quest's check reads it before adopting.

Validate on the real surface: a second scheduled run with `main` unchanged cancels itself,
the summary names the batch range, Valgrind's counts still reach Kixel Quest, and a release
dispatch on a red commit fails.

## Waiting

- kixel-ai/quest: quest/m0/ci/nightly-batch.md lands; check it is deleted on main

## Related

- [Nightly green](/quest/m0/nightly-green/README.md) - every red job this gate would hold
  releases on
