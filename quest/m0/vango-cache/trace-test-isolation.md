# [S] Isolate tracer tests that reap process-wide children

## Goal

Linux tracer tests can run together under threaded libtest in Cargo and vango without one test reaping another's child.

## Plan

[The metadata pipeline benchmark](https://github.com/kixel-ai/rust2/pull/1728) saw `classifies_what_the_tree_touched` fail at `child.wait()` with `ECHILD` under Cargo. In `vango/crates/vango-cache/src/trace/seccomp.rs`, `Trace::finish` requires all other children to have been waited for and calls `waitpid(-1, ...)`. Parallel tests in `trace/test.rs` share that child set.

- Give each trace that owns the process's children its own test process, keeping production tracing unchanged.
- Exercise overlapping traces under threaded libtest with a handshake that holds one child until another trace finishes. Check both direct child statuses and orphan collection.
