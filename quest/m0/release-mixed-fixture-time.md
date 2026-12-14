# [S] Reduce the mixed release fixture's runtime on macOS

## Goal

Keep the [mixed release workflow test](/release/tests/release.rs) out of nextest's slow report without changing thresholds or dropping its end-to-end assertions.

## Plan

During [the purity driver PR](https://github.com/kixel-ai/rust2/pull/1744), nextest reported `run_opens_one_auto_merged_fix_pr_and_a_gated_pr_per_unit_then_publishes_each_merge` as slow on macOS arm64. It passed in 67.277 seconds after [the Git setup savings](https://github.com/kixel-ai/rust2/pull/1777). Measure the remaining cost of the repeated release runs and their Git and Cargo subprocesses. Remove redundant work and remeasure both the isolated case and the release suite.

## Hosts

- macos - reproduce the observed slow run
