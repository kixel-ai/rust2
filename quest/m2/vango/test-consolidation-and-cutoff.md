# [L] Single-binary test linking and early cutoff in vango

## Goal

`vango test` consolidates compatible integration test targets into one linked test binary per crate (or workspace) to eliminate repeated link CPU across parallel test binaries while preserving test-result parity, and skips rebuilding downstream crates only when an upstream crate establishes both metadata compatibility (`DefIndex`/SVH) and symbol linkability.

## Plan

- **Consolidation with explicit refusal/skip rules**: Cargo compiles and links every file under `tests/*.rs` as a separate binary (tracked for `rust2`'s own tests in `#1552`). `vango test` synthesizes one harness crate only for compatible integration test files, skipping (keeping as a separate harness binary) any target that:
  - carries crate-level attributes (`#![feature]`, `#![recursion_limit]`, `#![no_std]`), `#[global_allocator]`, `harness = false`, or conflicting `mod common;` roots; or
  - introspects its own executable or exact test names (e.g. `ffi/tests/thread.rs` invoking itself with `--list` / `--exact wake_schedules_drain`, which would break under module-prefixed names).
  Verify exact test-result parity against stock Cargo on `moq` and `rust2`.
- **Sound early cutoff**: per [relink](/quest/m3/relink.md), a matching public API hash alone is insufficient on stock `rustc` because cached dependents embed raw `DefIndex` values and upstream SVHs (causing E0460 in transitive dependents) and may miss `share-generics` symbols. `vango` skips a dependent rebuild only when upstream `rustc` (or a future fork tracked in [the rustc fork ledger](/quest/m4/fork.md)) guarantees compatible metadata (`DefIndex`/SVH) and linkable symbols; otherwise it rebuilds dependents normally.
  - Measured 2026-12-09 on post-poll-first `moq` (`ee5ac74371`, 15 recent non-breaking `moq-net` commits): stock `.rmeta` byte identity holds on **0/15 (0.0%)** for `moq-relay`'s default `async` `moq-net` build and **3/15 (20.0%)** for core-only `moq-net --no-default-features`. Header-only stubs (tracked in [the rustc fork ledger](/quest/m4/fork.md) / rust#158844) raise this to **5/15 (33.3%)** on `moq-relay`'s `async` build (saving **56–72%** of `moq-relay` edit CPU per hit: **19.5s** of 32.5s CI `build`, **7.5s** of 13.2s CI `check`, **6.3s** of 8.8s dev `build`) and **7/15 (46.7%)** (**7/9 = 77.8%** of API-preserving commits) on core-only `moq-net --no-default-features` (realizable by `moq-relay` only if `moq-net`'s async sessions move into a separate downstream adapter crate, `moq-dev/moq#11226`). Moving public-API tests out of `moq-net/src/` (`moq-dev/moq#11227`) stops test-only edits from busting `libmoq_net.rmeta` immediately on stock Cargo/rustc.
- Measure `test-build`, `test-run`, and `test-edit` retired instructions on `moq` in [the build-speed benchmark](/bench/build/README.md).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the vango DAG and test runner integration

## Related

- [Relink without rebuilding](/quest/m3/relink.md) - tracks upstream rustc/cargo early-cutoff flags
- [Waiting: a rustc fork](/quest/m4/fork.md) - records rustc-side cutoff evidence if stock rustc cannot supply stable DefIndex/SVH
