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
  rather than being cancelled.
- The Report job's `needs` gains the batch job and the Valgrind call. It comments on or
  opens the nightly issue ([#766](https://github.com/kixel-ai/rust2/issues/766)'s title,
  "The nightly fails") when any needed job failed, and closes it only when every needed job
  succeeded. Today it closes on "nothing failed", so a batch step that fails to read the run
  history would skip every suite and close the issue on a run that tested nothing. A run the
  batch step cancelled because `main` is unchanged reports nothing.
- Only the batch job gets `actions: write`; every test job keeps read-only permissions.
- Release eligibility: a `main` commit is eligible only when a scheduled entry run that
  started after this quest's cutover tested it and passed, the Valgrind call included. A
  Nightly-only success from before the cutover never counts, even on the same commit, since
  it skipped Valgrind. Quest's nightly-green check must be pointed at (or filter to) those
  runs; if it reads every successful `nightly.yml` run, require the run to include the
  Valgrind job.
- Release paths here today: none publish yet. Each publish path carries quest's
  nightly-green check from its first enabled run, so no release ever publishes an
  unchecked commit: a dispatch on a red commit fails, and a cron cut picks the newest green
  one. A push trigger can never pass the check, since the entry run that tests a pushed
  commit starts later, so each automatic publish starts from a release cron (or a
  `workflow_run` of the entry workflow) that selects the newest nightly-green `main` commit
  and publishes the package version that commit declares, succeeding without publishing
  when crates.io (or the package's registry) already holds that version. Known paths:
  - rust2-std's crates.io release ([std-publish](/quest/m1/ffi-rs/std-publish.md), open as
    [#1145](https://github.com/kixel-ai/rust2/pull/1145), whose `std.yml` publishes on a push
    to `main`). `std.yml` needs the check, and the cron trigger in place of its push
    trigger, before it first publishes, whichever of it and this quest lands first. Its
    first release is published by hand before trusted publishing can be set up; that
    publish too comes from a nightly-green `main` commit, not a PR head, with whatever
    version that commit declares (0.1.0, or later if the crate moved before the nightly
    turned green). How #1145
    meets this if it lands before quest's check exists is under Waiting.
  - The shared std binding packages ([std-packages](/quest/m1/ffi-rs/std-packages/README.md)),
    the same way.
  - This quest adds the check to every publish workflow on `main` when it lands; a publish
    workflow that lands later adds it itself.
  - The gate must not deadlock: a scheduled job that exports through rust2-std (Binding
    packages' `package.py`, `bindings-test.yml`) must build against the checkout's runtime
    (`RUST2_STD`, as `just ffi` sets it), not crates.io's. Otherwise a commit that bumps
    rust2-std to an unpublished version fails the nightly, and the version can never
    publish because the nightly never passes. Check this when adopting, and fix it in the
    same PR.
  With the nightly red, no release can publish until
  [the nightly-green epic](/quest/m0/nightly-green/README.md) is done; that is the decided
  trade.
- The "Newest nightly" canary leaves `nightly.yml` for a dispatch-only workflow
  ([canary](/quest/m0/nightly-green/canary.md)). Until it does, it is `continue-on-error`
  and outside Report's `needs`; check that quest's nightly-green check ignores it rather
  than counting it as a pass or a failure.

Validate on the real surface: a second scheduled run with `main` unchanged cancels itself,
the summary names the batch range, Valgrind's counts still reach Kixel Quest, a failed batch
step leaves the nightly issue open, and a release dispatch on a red commit, or on a commit
only a pre-cutover run passed, fails.

## Waiting

- kixel-ai/quest: quest/m0/ci/nightly-batch.md lands; check it is deleted on main
- Maintainer: rust2-std's publish workflow `std.yml`, added by the draft
  [#1145](https://github.com/kixel-ai/rust2/pull/1145), publishes each new rust2-std version
  on a push to `main`, after a manual 0.1.0 publish from the reviewed PR head (crates.io
  trusts a workflow only for a crate that exists). The decided rule is that every release
  path carries the nightly-green check from its first enabled run, which also rules out a
  push trigger and a PR-head bootstrap, but quest's check does not exist until kixel-ai/quest's
  nightly batch lands, and #1145 may land first. How should #1145 meet the rule?
  - Land with publishing off (Recommended) - `std.yml` lands with no trigger that publishes (a dispatch would publish ungated too); this quest later adds the check and a release cron, and the first, hand-made publish waits for a nightly-green `main` commit, at the version it declares; #1145's code lands now and nothing publishes unchecked
  - Wait for this quest - #1145 gains a Required link here and lands with the check and the cron from the start, holding its exporter change until kixel-ai/quest's batch lands
  - Exempt rust2-std until the check exists - `std.yml` and the 0.1.0 bootstrap publish unchecked meanwhile, and this quest adds the check later, breaking the first-enabled-run rule for that window
