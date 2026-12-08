# [S] Plan the workspace once per rust2-release run

## Goal

Reuse `rust2-release run`'s single `HEAD` `Plan` in-process across all ready release unit builds instead of re-planning the workspace in a `bump --unit` subprocess per unit, keeping `verify` and merged-batch trust checks independent. Non-goals: adding a CLI `--plan FILE` boundary or skipping `cargo package` verification.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1532](https://github.com/kixel-ai/rust2/issues/1532)): ✅ refactor `run` and `bump` in m1 to share the precomputed `Plan` in-process (rejected: closing and paying N + 1 workspace plans per release-branch push).

Root cause (from [#1529](https://github.com/kixel-ai/rust2/pull/1529)):

- `release()` in `release/src/run.rs` plans `HEAD` once, then unconditionally spawns `bump --unit <slug> --json` as a subprocess for every ready unit (even already-current open gated PRs) before checking `current()`, re-running `plan::plan_workspace` (crates.io index fetches, baseline unpacking, git history scans, uncached external `check` commands such as `just api-diff --json`, and `cargo-semver-checks`) N + 1 times per push and exposing runs to crates.io index drift between unit builds.

Implementation:

- Split plan selection from apply/package in `release/src/bump.rs` so `run` can call an in-process `bump::apply_unit(&workspace, index, &plan, slug)` in each unit's scratch worktree, preserving `Plan.entries`, the stage lock, and per-unit scratch checkout isolation.
- Pass `CARGO_TARGET_DIR` (when unset) explicitly in `bump::cargo()` and `post-bump`, matching the pattern in `release/src/external.rs` and `release/src/publish.rs`, and compute `History::of` once per `release()`.
- Keep `rust2-release verify` and the landed-record trust check independent at their own commits.
- Measure external `check` invocation count and wall time across multiple ready units (including an all-current run) and verify generated trees and release records match byte-for-byte, including a staged-dependency case.

## Closes

- [#1532](https://github.com/kixel-ai/rust2/issues/1532)
