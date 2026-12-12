# [S] Trace build-script runs that name no rerun-if-changed path

## Goal

On Linux, `vango-shim` caches the run of a build script that prints no `rerun-if-changed` line, keyed on the files the run read, so such scripts (common in `-sys` crates) hit across worktrees instead of always running. Elsewhere such a run stays uncached.

## Plan

Found in [kixel-ai/rust2#1661](https://github.com/kixel-ai/rust2/pull/1661), which cached build-script runs and their GCC, Clang, and MSVC compiles (`vango/crates/vango-shim/src/script.rs` and `cc.rs`). A run without a `rerun-if-changed` line is uncached there, since Cargo reruns it for any change in its package.

Decided 2026-12-12 (maintainer, on [kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669)): ✅ trace build-script runs here rather than in [shim-and-tracing](/quest/m0/vango-cache/shim-and-tracing.md).
- On Linux, the trampoline runs such a script under `vango_cache::Trace`, as `vango-shim`'s rustc misses do, and keys the run on the inputs it read, leaving out what it wrote to `OUT_DIR`. The tracer's mode goes in the run's invocation key.
- Verification: a `build.rs` reading an undeclared file across two worktrees, a hit while the file matches and a miss after it changes.

## Hosts

- linux

## Waiting

- kixel-ai/rust2#1669: lands `vango_cache::Trace`, the seccomp read tracer this quest runs build scripts under. Check with `gh pr view 1669 --repo kixel-ai/rust2 --json state`.
