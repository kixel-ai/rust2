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

Decided by the maintainer on 2026-12-01: ✅ the canary becomes dispatch-only (rejected:
keeping it on the schedule, red nearly every day; bumping whenever it breaks, far more bump
work than one run every six weeks).

Move the job to a workflow only `workflow_dispatch` starts (or a dispatch input of
`nightly.yml`), out of the scheduled run, and edit the [nightly bump](/quest/m0/nightly-bump.md)'s
Plan, which starts each run "from the nightly's 'Newest nightly' job", to dispatch it on the
bump's branch first instead.
