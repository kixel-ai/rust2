# [M] Share the remaining foreign builds, lints and verdicts

## Goal

Extend [foreign actions](/vango/README.md#foreign-actions) to eligible links, lint checks and test verdicts in `ffi` and `nightly/ts`. Keep the local stamp and offline execution path. Never share a verdict whose checks, effects or inputs cannot be reproduced.

## Plan

Decided 2026-12-14 (afk, /quest-afk): retain adoption work after [the initial compiler integration](https://github.com/kixel-ai/rust2/pull/1880). The CLI, Kotlin API, C and Kotlin shapes, wasm-bindgen and Swift modules establish the shared path.

- Audit remaining `Step::run` and `Step::check` sites for javac, Go, C++, tsc, esbuild, mypy and pyright. Separate deterministic commands from closure assertions and replay every assertion on hits. Keep expected failures, in-place writes, incomplete traces and fresh scheduling runs local.
- Compare actual outputs and verdicts across worktrees, invalidate on fixture, tool, environment and filter changes, and verify that agent results cannot satisfy CI or release requests.
- Measure CPU and misses for cold-worktree `just ffi test` and `just ts test` against local stamps for the added actions. Include live queue measurements after cutover.

## Related

- [Fleet cutover](/quest/m0/vango-cache/rust2-cutover.md) - owns the initial cold-worktree and live queue comparison
