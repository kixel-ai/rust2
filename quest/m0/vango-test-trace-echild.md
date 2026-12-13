# [S] Fix the vango test ECHILD flake in the vango-cache trace test

## Goal

`vango-cache`'s `trace::test::classifies_what_the_tree_touched` passes on every `vango test` run, as it does under `cargo test`, or its cause is found and fixed in vango's harness or `Trace::spawn`.

## Plan

The parity check [PR 1699](https://github.com/kixel-ai/rust2/pull/1699) made `bench/build/vango.sh` fail on divergence, and its first `vango.sh rust2` run failed this test only under `vango test`: `child.wait().unwrap()` at `vango/crates/vango-cache/src/trace/test.rs:41` returned `Os { code: 10, kind: Uncategorized, message: "No child processes" }` (ECHILD). The next run, with nothing changed, passed, so it is intermittent.

- Reproduce by looping `vango test --package=vango-cache trace::` under `taskset` to one core (never by loading the host), then find what reaps or ignores the child: a `SIGCHLD` disposition the harness or daemon sets or inherits, a `waitpid(-1)` elsewhere in the test binary, or the seccomp tracer in `Trace::spawn`.
- Fix the root cause with a test that fails before the fix.
