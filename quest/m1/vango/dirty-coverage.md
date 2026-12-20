# [L] Collect exact dirty coverage without a second full link

## Goal

Repeated edits collect the same reached functions as a normally linked instrumented test at lower total CPU cost. Incomplete evidence never yields a reusable verdict.

## Plan

Keep ordinary selection in place and block dirty verdict reuse until dirty coverage proves both equivalence and savings. [Selective relinking](/bench/build/README.md#selective-dirty-relinking) compiled the selected instrumented roots because cached clean objects can reference generic instances a dirty library no longer exports. Core reached sets matched, but the second edit cost 155.18 CPU-s versus 153.42 for a full relink. Async rejected differing paired compile inputs before comparison.

Require exact per-case reached sets against a full SanCov relink across repeated edits, new and removed callees, indirect calls and teardown. Reject truncated evidence and deliberately wrong mappings. Measure CPU and instructions including indexing on the repeated moq-net edits.

## Waiting

- Maintainer: Selective relinking did not show consistent CPU savings and async coverage remains unproven. Which direction should dirty coverage take?
  - Keep ordinary selection and revisit the cost of running instrumented cases before another link optimization (Recommended) - skipping other roots saved under 1% of instructions.
  - Continue selective relinking - first isolate the async input mismatch and demonstrate end-to-end savings.

## Hosts

- linux - native GNU ELF and SanCov

## Closes

- [#1951](https://github.com/kixel-ai/rust2/issues/1951)

## Related

- [Local verdict reuse](/quest/m1/vango/affected-default-and-verdict-cache.md) - requires proven dirty evidence
