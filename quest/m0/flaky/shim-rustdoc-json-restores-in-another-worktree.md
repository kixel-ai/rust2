# [S] Fix the flaky test shim-rustdoc-json-restores-in-another-worktree

## Goal

Fix `vango-shim::shim rustdoc_json_restores_in_another_worktree` so it passes reliably, or delete it, and remove its skip.
quest land watch disabled it after the land fixer judged it flaky in
more than one `merge_group` build.

Failing jobs:

- [Job 1](https://github.com/kixel-ai/rust2/actions/runs/49010341409/job/150747698794)
- [Job 2](https://github.com/kixel-ai/rust2/actions/runs/49011640355/job/150752090723)
