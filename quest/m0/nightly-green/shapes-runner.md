# [M] Keep the nightly shapes run within its hosted runner

## Goal

Nightly's "Shapes in every language" finishes `just ffi shapes` on its `ubuntu-24.04-arm`
runner, every language's sampled shapes round-tripped, instead of the runner shutting down
mid-run.

## Plan

Failing on every run since the job grew to every language on 2026-11-20 (one cancelled)
([job 142115466697](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115466697)):

```
SLOW [>900.000s] rust2-ffi::fixtures shapes::nightly::cpp
##[error]The runner has received a shutdown signal. This can happen when the runner service is stopped, or a manually started runner is canceled.
SIGTERM [ 544.156s] (8/9) rust2-ffi::fixtures shapes::nightly::go
SIGTERM [ 859.264s] (9/9) rust2-ffi::fixtures shapes::nightly::cpp
Process completed with exit code 143.
```

The shutdown comes about 19 minutes into a 60-minute job, well inside nextest's 50-minute
bound, with seven languages passed and `cpp` and `go` still running, so it is the runner
dying, not a timeout. GitHub's annotations name no cause. The usual ones on a hosted runner
are memory or disk exhaustion (4 vCPUs, 16 GB). Measure first: run the job's command with
peak memory and disk use sampled (for example `systemd-run --user --scope -p MemoryMax=16G`
locally, plus `du` of `ffi/target` over the run), and find which test's build or program
holds them. Then fix that cause, such as sharing one build across the shapes or bounding
the concurrent `cpp` and `go` builds; a larger runner, or splitting the job, only if the
measurement shows the work itself needs more than the runner has.

Culprit: [#879](https://github.com/kixel-ai/rust2/pull/879) - sampled more shapes,
positions, and seeds in every language, which the job's first run already could not finish
(found by check).

## Related

- [Test verdict](/quest/m0/test-verdict.md) - its keyed replays could cut this job's rebuilds
