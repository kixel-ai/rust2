# [S] Fix the flaky test rust2-ffi-api-swift

## Goal

Fix `rust2-ffi api_swift` so it passes reliably, or delete it, and remove its skip.
quest land watch disabled it after the land fixer judged it flaky in
more than one `merge_group` build.

Failing jobs:

- [Job 1](https://github.com/kixel-ai/rust2/actions/runs/43486927605/job/132097727663)
- [Job 2](https://github.com/kixel-ai/rust2/actions/runs/47545727788/job/145753800321)
