# [S] Run the scheduled suites as one 6-hourly batch, scoped to what changed

## Goal

rust2 adopts kixel-ai/quest's shared nightly batch step
([kixel-ai/quest#1154](https://github.com/kixel-ai/quest/pull/1154), its
`quest/m0/ci/nightly-batch.md`). Batches are signal and alerts only: no release reads them,
since every release candidate runs its own [release checks](/quest/m0/release-checks.md).

- **One entry workflow, every 6 h:** `nightly.yml` runs on a 6-hourly schedule with quest's
  batch step, and calls every other scheduled suite as a reusable workflow. Its batch step
  cancels its own run when `main` was already tested and no weekly suite is due; otherwise
  it tests the commits since then and writes that range to the job summary.
- **Scoped suites in two tiers:** each suite declares its inputs and a tier. A `batch` suite
  runs only when its inputs changed since the commit it last tested; a `weekly` suite runs
  once a week, uncached.
- **Alerts per suite:** a failing suite opens or updates its own incident, and only a later
  passing run of that suite resolves it.

## Plan

Decided by the maintainer (cross-repo CI plan in kixel-ai/dotfiles, and kixel-ai/quest's
`/quest-plan` in [kixel-ai/quest#1150](https://github.com/kixel-ai/quest/pull/1150) and
[kixel-ai/quest#1154](https://github.com/kixel-ai/quest/pull/1154)):

- ✅ 2026-11-30: a 6 h cadence for every repository now, red nightlies included (rejected:
  moving each repository only once its nightly is green; waiting for Kixel Quest's own
  coalescing).
- ✅ 2026-12-01: batches are signal and alerts only, each suite scoped to its changed inputs
  in a `batch` or `weekly` tier, with alerts kept per suite (rejected: every suite in every
  batch; a nightly-green check that releases only commits a batch found green, which
  scoped batches would have to carry across commits). This supersedes the 2026-11-30 choice
  that releases publish only nightly-green commits: no plan here gates a release on a batch.
- ✅ 2026-12-01: weekly suites are signal only, and interop never gates a release.

Suites and tiers, from what each job checks (times from
[run 46494457546](https://github.com/kixel-ai/rust2/actions/runs/46494457546), in
[release-check time](/quest/m0/release-checks-time.md)):

- `batch`: Gate, Binding packages, Packages, the moq export and its staging, the C++
  compilers, Android, React Native, Web binding in browsers, Unity, sanitizers and Miri,
  Shapes, Dispatch coverage, and Census. Each declares the inputs its module reads, which
  `sh/dispatch.sh` already maps per module (Dispatch coverage checks that map).
- `weekly`: the crate corpus, and the benches (Benchmark, Bench the bindings, Valgrind's
  counts), which measure rather than check. Valgrind stays dispatchable with its
  `benchmarks` input, which Kixel Quest's bisect uses; quest's batch step counts only
  marked dispatches, so those never hide a commit. Check that Kixel Quest still finds
  Valgrind's `kixel-metrics` artifact once it runs inside the entry workflow.
- The "Newest nightly" canary leaves the schedule ([canary](/quest/m0/nightly-green/canary.md)).

Settled from review (round 3 on this plan): a failed batch step must alert, never read as
every suite skipped. The batch step's own failure opens its own incident, a skipped suite
neither passes nor fails, and no incident resolves on a run in which its suite did not
pass. The Report job's single issue, [#766](https://github.com/kixel-ai/rust2/issues/766),
becomes quest's per-suite incidents; close #766 by hand when this lands, with a link to the
first batch.

- `nightly.yml`'s `concurrency` becomes one group per workflow on `main` with
  `cancel-in-progress: false`, so a run longer than 6 h coalesces.
- Only the batch job gets `actions: write`; every test job keeps read-only permissions.
- Batches stay on GitHub's hosted runners, which run a public repository's async work free
  (kixel-ai/dotfiles' runner classes plan).

Validate on the real surface: a second scheduled run with `main` unchanged cancels itself, a
batch changing only `ts/` runs only the suites whose inputs it touches, a weekly suite runs on
an unchanged `main` when due, and a red suite's incident survives a batch that skipped it.

## Waiting

- kixel-ai/quest: quest/m0/ci/nightly-batch.md lands; check it is deleted on main

## Related

- [Nightly green](/quest/m0/nightly-green/README.md) - the red suites these batches alert on
- [Release checks](/quest/m0/release-checks.md) - what gates a release instead
