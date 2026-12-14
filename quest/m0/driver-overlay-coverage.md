# [M] Keep driver overlay tests within the dispatch coverage run

## Goal

The driver coverage check finishes tracing all overlay cases without losing the lane's read set to a nextest timeout.

## Plan

In [PR #1773](https://github.com/kixel-ai/rust2/pull/1773), `sh/coverage.py driver` on a shared Linux host lost the trace when `library_code_that_expands_differently_under_test_is_refused` hit 60 seconds. It passed in 2.3 seconds in ordinary CI on the same tree. The foreign macro case took 53 seconds under tracing.

Measure which compiler or subprocess work in [the overlay tests](/nightly/driver/vango/tests/overlay.rs) accounts for the delay under the nightly's strace invocation. Remove the bottleneck while retaining comparison with stock rustc, the test bounds and the coverage check's read set. Verify with both the traced lane and ordinary driver tests.
