# [L] Collect exact dirty coverage without a second full link

## Goal

Repeated edits collect the same reached functions as a normally linked instrumented test at lower total CPU cost. Incomplete evidence never yields a reusable verdict.

## Plan

Keep ordinary selection in place and block dirty verdict reuse until dirty coverage proves both equivalence and savings. [Selective relinking](/bench/build/README.md#selective-dirty-relinking) compiled the selected instrumented roots because cached clean objects can reference generic instances a dirty library no longer exports. Core reached sets matched, but the second edit cost 155.18 CPU-s versus 153.42 for a full relink. Async rejected differing paired compile inputs before comparison.

Require exact per-case reached sets against a full SanCov relink across repeated edits, new and removed callees, indirect calls and teardown. Reject truncated evidence and deliberately wrong mappings. Measure CPU and instructions including indexing on the repeated moq-net edits.

Decided 2026-12-20 (maintainer, /quest-run): ✅ Keep ordinary selection and revisit the cost of running instrumented cases before another link optimization — skipping other roots saved under 1% of instructions (rejected: continuing selective relinking).

## Waiting

- Maintainer: choose the no-second-link design before this quest can complete. See the [instrumented case cost measurements](/bench/build/README.md#instrumented-case-cost).
  - Implement and measure a no-second-link path for repeated edits (Recommended) - resolves the quest's remaining prerequisite.
  - Keep ordinary selection and dirty verdict reuse disabled until that path exists - leaves this quest open.

## Hosts

- linux - native GNU ELF and SanCov

## Closes

- [#1951](https://github.com/kixel-ai/rust2/issues/1951)

## Related

- [Local verdict reuse](/quest/m1/vango/affected-default-and-verdict-cache.md) - requires proven dirty evidence
