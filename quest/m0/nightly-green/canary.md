# [XS] Take the newest-nightly canary off the schedule

## Goal

No scheduled job is red by design: the "Newest nightly" canary, which fails whenever the
newest rustc nightly breaks a driver, stops running on the schedule, and the
[nightly bump](/quest/m0/nightly-bump.md) still gets its work list when a run starts.

## Plan

Red on every run since it was added on 2026-11-13 with
[#729](https://github.com/kixel-ai/rust2/pull/729)
([job 142115466960](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115466960)):

```
error[E0603]: enum `ErrorOutputType` is private
error: could not compile `rust2-driver` (lib) due to 1 previous error
```

That is rustc's internals moving, the bump's work, not a break on main. The job is
`continue-on-error` and outside the Report job's `needs`, so it fails no run and opens no
issue, but it shows red on every run, and the maintainer's 2026-11-30 rule leaves no red
scheduled job standing, quarantined or not. Nothing acts on it between bumps, which come
every six weeks (the next is scheduled 2026-12-24).

Decided 2026-12-01 by the maintainer
([comment](https://github.com/kixel-ai/rust2/pull/1152#issuecomment-7315542539)): ✅ dispatch
only (rejected: keeping it on the schedule; bumping whenever it breaks).

- Move the `canary` job out of `nightly.yml` into its own workflow, `canary.yml`, whose only
  trigger is `workflow_dispatch`, keeping its steps (`sh/canary.sh`, then every module's
  checks and tests). Drop `continue-on-error`: a dispatched run's failures are the bump's
  work list, and a red run is the expected start of one. Keep `contents: read` only.
- The [nightly bump](/quest/m0/nightly-bump.md)'s Plan, which starts each run "from the
  nightly's 'Newest nightly' job", instead dispatches `canary.yml` on the bump's branch when
  the run starts (`gh workflow run canary.yml --ref <branch>`) and works from that run's
  failures. Update that bullet in the same PR.
- Delete the canary row from [the epic's table](/quest/m0/nightly-green/README.md) and this
  file when it lands.

Validate on the real surface: a dispatch of `canary.yml` runs and reports the newest
nightly's channel in its summary, and the next scheduled `nightly.yml` run has no
"Newest nightly" job.
