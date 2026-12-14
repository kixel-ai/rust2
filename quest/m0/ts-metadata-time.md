# [S] Diagnose slow warm metadata checks in rust2-ts

## Goal

Keep [the incremental metadata test](/nightly/ts/tests/metadata.rs) from holding up
the TS suite. In [the ends measurements](https://github.com/kixel-ai/rust2/pull/1770)
on Linux it took 366.086 seconds of a 366.128-second suite and timed out after 610.808 seconds
on warm replay. Earlier runs took 2–4 seconds. The timed-out test had written the
third edit and its warm metadata, so the initial driver build alone cannot explain it.

## Plan

Measure the shared driver build and lock waits separately from the clean and incremental
compiler invocations. Check for contention under normal suite runs and fix the measured
delay. Preserve every edit, the comparison with plain rustc, and the slow threshold.
