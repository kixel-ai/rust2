# [S] Fix the ECHILD flake in the vango-cache trace test

## Goal

`vango-cache`'s `trace::test::classifies_what_the_tree_touched` passes on every `cargo test` and `vango test` run, with its cause found and fixed in `Trace` or the test.

## Plan

The parity check [PR 1699](https://github.com/kixel-ai/rust2/pull/1699) added to `bench/build/vango.sh` caught `trace::test::classifies_what_the_tree_touched` failing in one of two `vango.sh rust2` runs under `vango test` and, in a later run, under `cargo test` (both: `child.wait().unwrap()` at `vango/crates/vango-cache/src/trace/test.rs:41` returned `Os { code: 10, message: "No child processes" }`, ECHILD). So it is an intermittent test or `Trace` bug, not vango's harness.

- Reproduce by looping `vango test --package=vango-cache trace::` with `-- --test-threads=2` (the failing run had concurrent trace tests; a one-core `taskset` alone makes libtest run one at a time) and the process pinned with `taskset` (never by loading the host), then find what reaps the child: a `waitpid(-1)` in `Trace::finish` (`vango/crates/vango-cache/src/trace/seccomp.rs:244`) collecting another concurrent trace test's child is the first suspect.
- Fix the root cause with a test that fails before the fix.
