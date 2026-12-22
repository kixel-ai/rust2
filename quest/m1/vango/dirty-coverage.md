# [L] Collect exact dirty coverage without a second full link

## Goal

Repeated edits collect the same reached functions as a normally linked instrumented test at lower total CPU cost. Incomplete evidence never yields a reusable verdict.

## Plan

First, time the instrumented tests separately from compiling and linking them on the repeated moq-net edits. If running the selected instrumented cases and recording what they reach (not the reusable clean index) already costs as much CPU as all of ordinary selection, no design without a second full link can win: record the numbers in [bench/build](/bench/build/README.md#selective-dirty-relinking) and end the quest there. Otherwise continue below.

[PR #2120](https://github.com/kixel-ai/rust2/pull/2120) measured moq-net's core mode on a shared ARM host on 2026-12-22, one sample each:

| Run | CPU-s | Instructions |
| --- | ---: | ---: |
| Full SanCov producer, clean source | 289.45 | 1.30 trillion |
| Ordinary selection | 36.42 | 212 billion |
| All tests | 60.95 | 366 billion |

The producer is [vango-affected.sh](/bench/build/vango-affected.sh)'s `core-produce` step: it builds, links and runs every instrumented case on the unedited source. So its total isn't the cost of linking alone or of a repeated edit's relink; compare it with the clean index in the earlier table. Async stopped there with `invalid guard dump`. Its [reverted diagnostic](https://github.com/kixel-ai/rust2/commit/f727c028d44b706b3077f670a159e2565e35bb82) runs the selected cases under a full SanCov link and diffs their reached rows, a possible start for the timing and the oracle.

Keep ordinary selection in place and block dirty verdict reuse until dirty coverage proves both equivalence and savings. [Selective relinking](/bench/build/README.md#selective-dirty-relinking) compiled the selected instrumented roots because cached clean objects can reference generic instances a dirty library no longer exports. Core reached sets matched, but the second edit cost 155.18 CPU-s versus 153.42 for a full relink. Async rejected differing paired compile inputs before comparison.

Require exact per-case reached sets against a full SanCov relink across repeated edits, new and removed callees, indirect calls and teardown. Reject truncated evidence and deliberately wrong mappings. Measure CPU and instructions including indexing on the repeated moq-net edits.

Decided 2026-12-20 (maintainer, /quest-run): ✅ Keep ordinary selection and revisit the cost of running instrumented cases before another link optimization — skipping other roots saved under 1% of instructions (rejected: continuing selective relinking).

Decided 2026-12-22 (maintainer): ✅ Close PR #2120 and keep this quest, timing the instrumented tests separately from the linking first.

## Hosts

- linux - native GNU ELF and SanCov

## Closes

- [#1951](https://github.com/kixel-ai/rust2/issues/1951)

## Related

- [Local verdict reuse](/quest/m1/vango/affected-default-and-verdict-cache.md) - requires proven dirty evidence
