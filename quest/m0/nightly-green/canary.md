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

Once decided, the recommended option moves the job to a workflow that only
`workflow_dispatch` starts (or a dispatch input of `nightly.yml`), and the nightly bump's
Plan, which starts each run "from the nightly's 'Newest nightly' job", dispatches it on the
bump's branch first instead.

## Waiting

- Maintainer: The "Newest nightly" canary in `nightly.yml` builds every driver on the newest
  rustc nightly and is red on every run until the six-weekly bump ports the drivers. It fails
  no run (`continue-on-error`) but is the one job red by design, against the rule that every
  red scheduled job is fixed or removed. What should happen to it?
  - Dispatch only (Recommended) - move it to a workflow the nightly bump dispatches when a run starts, so its failures arrive as that run's work list and no scheduled job is red between bumps
  - Keep it on the schedule - early warning of rustc's changes, at the cost of a job that is red nearly every day and a run that is never all green
  - Bump whenever it breaks - keep it scheduled and port the drivers each time it goes red, far more bump work than one run every six weeks
