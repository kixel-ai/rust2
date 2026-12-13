# [S] Shorten the mixed release workflow test on Windows

## Goal

Reduce time in [the mixed release fixture](/release/tests/release.rs). In [the xtask port](https://github.com/kixel-ai/rust2/pull/1759), `run_opens_one_auto_merged_fix_pr_and_a_gated_pr_per_unit_then_publishes_each_merge` took 63.930 seconds of the 101-second Windows release lane.

## Plan

Measure fixture preparation, Git process launches and each mock merge and publish step. Remove repeated setup or queries where inputs are unchanged, retaining real Git history and all assertions across the fix and breaking releases. Check the isolated test and whole lane on Windows before and after.

## Hosts

- windows
