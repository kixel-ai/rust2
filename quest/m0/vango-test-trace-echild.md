# [S] Stop Trace::finish from reaping children it does not own

## Goal

`vango-cache`'s `trace::test::classifies_what_the_tree_touched` passes under plain `cargo test -p vango-cache`, as it already does under `just ci`'s nextest.

It fails on `main` (`b1169c69`) under `quest gate cargo test -p vango-cache --lib trace::` with `No child processes` (`ECHILD`) at its `child.wait()`, found in [kixel-ai/rust2#1698](https://github.com/kixel-ai/rust2/pull/1698). `Trace::finish` reaps with `waitpid(-1)`, so it takes any child of the process. Plain `cargo test` runs the trace tests as threads of one process, so `waits_for_descendants_that_outlive_the_child`'s `finish` can reap the other test's `sh` before that test waits for it. nextest runs each test in its own process, which hides the race. The shim spawns one traced child per process, so production meets `finish`'s documented contract today. [kixel-ai/rust2#1699](https://github.com/kixel-ai/rust2/pull/1699)'s parity check in `bench/build/vango.sh` also caught it intermittently under `vango test` and `cargo test`.

In [the pipeline benchmark](https://github.com/kixel-ai/rust2/pull/1728), all 6,479 moq outcomes agreed. Only the tracer tests differed on rust2, with `ECHILD` under either tool.

## Plan

Reproduce by looping `vango test --package=vango-cache trace::` (or `cargo test -p vango-cache --lib trace::`) with `-- --test-threads=2`, since a one-core `taskset` alone makes libtest run the tests one at a time, and pin the process with `taskset` rather than loading the host.

Fix this in the API, not the tests. Make `finish` reap only the traced tree's own orphans, so a caller holding other children cannot lose them. For example, run the tree under an intermediate subreaper the trace forks, rather than making the calling process the subreaper. Keep the subreaper's guarantee that orphans stay descendants the supervisor may read under Yama's `ptrace_scope=1`. Then drop the "call it once every other child has been waited for" caveat from `finish`'s docs. Add a test that holds an unrelated child across a trace's `finish` and waits for it afterwards. That test must fail against today's `waitpid(-1)`.

Make the overlap deterministic. Use `waitid` with `WNOWAIT` to observe an unrelated child's exit without collecting it, finish the traced tree, then require the unrelated child's owner to collect its exact exit status. For two overlapping traces, check both direct child statuses and orphan collection. Test isolation alone hides the production race. Require child-specific reaping before [parallel runtime tracing](/quest/m1/vango/test-sandbox-and-preload.md), as tracked by [the sandbox plan](https://github.com/kixel-ai/rust2/pull/1776) and [the pipeline benchmark](https://github.com/kixel-ai/rust2/pull/1728).
