# [S] Run the scheduled suites as one daily batch

## Goal

rust2 adopts kixel-ai/quest's shared nightly batch
([kixel-ai/quest#1150](https://github.com/kixel-ai/quest/pull/1150), its
`quest/m0/ci/nightly-batch.md`): `nightly.yml` runs on a daily schedule and calls the
repository's other scheduled suite, `valgrind.yml`, as a reusable workflow, so both test
the same commit. Its batch step cancels its own run when the newest scheduled run that
tested something already tested the current `main` commit; otherwise it tests the commits
since then and writes that range to the job summary.

Non-goal: release gating. rust2 opts out of the shared plan's "release only nightly-green
commits" rule by the maintainer's choice of 2026-12-01
([comment](https://github.com/kixel-ai/rust2/pull/1152#issuecomment-7316684003)): rust2's
publish paths, such as rust2-std's `std.yml`
([std-publish](https://github.com/kixel-ai/rust2/pull/1145)), don't wait on a nightly-green commit, and
this quest adds no release cron or check to them.

## Plan

Decided 2026-11-30 (maintainer, cross-repo CI plan in kixel-ai/dotfiles and `/quest-plan` of
[kixel-ai/quest#1150](https://github.com/kixel-ai/quest/pull/1150)):

- ✅ Batches for every repository now, red nightlies included (rejected: moving each
  repository only once its nightly is green; waiting for Kixel Quest's own coalescing).
  Amended 2026-12-23 (maintainer): ✅ at most once a day (rejected: every 6 h).

Decided 2026-12-01 (maintainer, this repository only):

- ✅ No nightly release gate: publish paths don't wait on a nightly-green commit (rejected:
  every publish path carries quest's nightly-green check from its first enabled run).

Guidance:

- `valgrind.yml` gains `workflow_call` and loses its own `schedule`. Keep its
  `workflow_dispatch` and `benchmarks` input, which Kixel Quest's bisect dispatches; quest's
  batch counts only `schedule` runs of the entry workflow, so those dispatches hide no
  commit. Fold Valgrind's `kixel-metrics` artifact into the entry run where Kixel Quest reads
  it, and check that Kixel Quest still finds it there.
- `nightly.yml`'s `concurrency` becomes one group per workflow on `main` with
  `cancel-in-progress: false`, as quest's guidance asks, so a run longer than a day coalesces
  rather than being cancelled.
- The Report job's `needs` gains the batch job and the Valgrind call. It comments on or
  opens the nightly issue (found by its exact title, "The nightly fails") when any needed
  job failed, and closes it only when every needed job succeeded. Today it closes on
  "nothing failed", so a batch step that fails to read the run history would skip every
  suite and close the issue on a run that tested nothing. A run the batch step cancelled
  because `main` is unchanged reports nothing.
- Only the batch job gets `actions: write`; every test job keeps read-only permissions.

Validate on the real surface: a second scheduled run with `main` unchanged cancels itself,
the summary names the batch range, Valgrind's counts still reach Kixel Quest, and a failed
batch step leaves the nightly issue open.

Decided 2026-12-22 (maintainer): ✅ Resume after the first fully green nightly, replacing the
2026-12-01 pause and, for this repository, the "red nightlies included" part of the 2026-11-30
decision (rejected: resuming now; keeping it paused; dropping it).

## Waiting

- kixel-ai/rust2: the first fully green nightly after 2026-12-22. It has happened once `gh run list -R kixel-ai/rust2 -w nightly.yml -b main -e schedule -s success --created '>2026-12-22'` lists a run. [nightly-green](/quest/m0/nightly-green/README.md) does the fixing, but this quest doesn't wait for that epic to finish
