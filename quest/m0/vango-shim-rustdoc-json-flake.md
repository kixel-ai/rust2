# [S] Fix the rustdoc_json_restores_in_another_worktree flake

## Goal

`vango-shim`'s `rustdoc_json_restores_in_another_worktree` (`vango/crates/vango-shim/tests/shim.rs`) passes on every run of `just ci`'s `vango` lane, with its root cause fixed rather than its assertion loosened.

## Plan

During `just ci` for [PR #1675](https://github.com/kixel-ai/rust2/pull/1675) on 2026-12-12 (a diff that touches no vango code, only the root `Cargo.toml` and `Cargo.lock`), it failed once at `shim.rs:601`: after the JSON `cargo doc` of workspace `a`, the cache stats read `(actions, local_hits) = (6, 2)` where the test expects `(compiles + 3, compiles)` = `(5, 2)`, so one more action was stored than the three crates' JSON. It passed when rerun alone. Reproduce it without loading the host, such as by pinning the test to one core with `taskset` or delaying the shim's store path, and find whether the HTML pass's store lands after the test reads `compiles`, or the JSON pass stores a fourth action under contention; fix that ordering or the count in the shim, not the test's bound.
