# [L] Single-binary test linking and early cutoff in vango

## Goal

`vango test` consolidates compatible integration test targets into one linked test binary per crate (or workspace) to eliminate repeated link CPU across parallel test binaries while preserving test-result parity, and skips rebuilding downstream crates only when an upstream crate establishes both metadata compatibility (`DefIndex`/SVH) and symbol linkability.

## Plan

- **Consolidation with explicit refusal/skip rules**: Cargo compiles and links every file under `tests/*.rs` as a separate binary (tracked for `rust2`'s own tests in `#1552`). `vango test` synthesizes one harness crate only for compatible integration test files, skipping (keeping as a separate harness binary) any target that:
  - carries crate-level attributes (`#![feature]`, `#![recursion_limit]`, `#![no_std]`), `#[global_allocator]`, `harness = false`, or conflicting `mod common;` roots; or
  - introspects its own executable or exact test names (e.g. `ffi/tests/thread.rs` invoking itself with `--list` / `--exact wake_schedules_drain`, which would break under module-prefixed names).
  Verify exact test-result parity against stock Cargo on `moq` and `rust2`.
- **Sound early cutoff**: per [relink](/quest/m3/relink.md), a matching public API hash alone is insufficient on stock `rustc` because cached dependents embed raw `DefIndex` values and upstream SVHs (causing E0460 in transitive dependents) and may miss `share-generics` symbols. `vango` skips a dependent rebuild only when upstream `rustc` (or a future fork tracked in [the rustc fork ledger](/quest/m4/fork.md)) guarantees compatible metadata (`DefIndex`/SVH) and linkable symbols; otherwise it rebuilds dependents normally.
- Measure `test-build`, `test-run`, and `test-edit` retired instructions on `moq` in [the build-speed benchmark](/bench/build/README.md).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the vango DAG and test runner integration

## Related

- [Relink without rebuilding](/quest/m3/relink.md) - tracks upstream rustc/cargo early-cutoff flags
- [Waiting: a rustc fork](/quest/m4/fork.md) - records rustc-side cutoff evidence if stock rustc cannot supply stable DefIndex/SVH
