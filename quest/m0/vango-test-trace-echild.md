# [S] Fix the ECHILD flake in the vango-cache trace test

## Goal

`vango-cache`'s `trace::test::classifies_what_the_tree_touched` passes on every `cargo test` and `vango test` run, with its cause found and fixed in `Trace` or the test.

## Plan

[The parity check](https://github.com/kixel-ai/rust2/pull/1699) and [the metadata pipeline benchmark](https://github.com/kixel-ai/rust2/pull/1728) caught intermittent `ECHILD` at `child.wait()` under both Cargo and vango. Linux tracer tests share libtest's child set. In `vango/crates/vango-cache/src/trace/seccomp.rs`, `Trace::finish` assumes all direct children have been waited for and calls `waitpid(-1, ...)` to collect orphans.

- Reproduce with `vango test --package=vango-cache trace:: -- --test-threads=2` pinned to one core with `taskset`. Confirm which trace reaps the missing child.
- Add a regression test that overlaps two traces under threaded libtest. Use a handshake to leave one direct child exited but unwaited while the other trace finishes, then collect its status. Check both direct child statuses and orphan collection. Verify the test fails before the fix.
- If the traces compete for children, give each trace its own test process and leave production tracing unchanged. Verify with both Cargo and vango.
