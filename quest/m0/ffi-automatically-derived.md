# [S] Use builtin_derived instead of is_automatically_derived in clone_shares and dense

## Goal

Replace raw `tcx.is_automatically_derived(imp)` checks in `ffi/src/collect.rs`'s `clone_shares` and `dense` bitwise-equality rules with `self.builtin_derived(imp)` (matching `leaf_impl`), so proc-macro derives that emit `#[automatically_derived]` with custom `Clone` or `PartialEq` logic (such as `derivative` or `educe`) are never silently miscompiled.

Non-goals: changing how `leaf_impl` proves built-in derives or altering `Arc`/`Rc` handle semantics for genuine built-in derives.

## Plan

Culprit PRs: [kixel-ai/rust2#430](https://github.com/kixel-ai/rust2/pull/430) (`clone_shares`) and [kixel-ai/rust2#742](https://github.com/kixel-ai/rust2/pull/742) (`dense` bitwise equality).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ fix as an `m0` correctness blocker (rejected: deferring or filing as an issue).

- `ffi/src/collect.rs`'s `leaf_impl` already documents that `#[automatically_derived]` proves nothing alone because any procedural macro or hand-written impl can emit it, and checks `self.builtin_derived(imp)` instead.
- Update `clone_shares` and `dense` in `ffi/src/collect.rs` to require `self.builtin_derived(imp)`.
- Add a regression test in `ffi/fixtures/edge` with a `#[automatically_derived]` `PartialEq` impl that ignores a field (and a `#[automatically_derived]` `Clone` impl with observable behavior) and verify differential parity against native Rust.
