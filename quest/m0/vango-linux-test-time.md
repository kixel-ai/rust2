# [S] Prevent Linux Vango fixture tests from timing out together

## Goal

Keep the Linux Vango lane within the existing nextest limits on shared hosts without dropping Cargo comparisons or changing test concurrency.

## Plan

In [the repeat-splice PR](https://github.com/kixel-ai/rust2/pull/1779), a Linux run of `just ci` timed out four graph tests, `rejects_a_stale_or_unreadable_workspace` and `test_targets_share_one_binary_unless_they_would_differ` together at 60 seconds. Twenty other tests passed slowly, including the repeat-splice case at 56.5 seconds after 6.7 seconds on its previous run.

Trace time in Cargo subprocesses and lock waits, starting with [fixture setup](/vango/crates/vango/tests/fixture/mod.rs) running offline lockfile generation per workspace. Separate shared waits from actual compile work and remove the measured bottleneck. Compare the affected cases alone and in the full lane, preserving isolated workspace edits and a real Cargo oracle.

## Hosts

- linux

## Related

- [macOS graph comparisons](/quest/m0/vango-graph-test-time.md) - narrower investigation of the unit graph test on macOS
