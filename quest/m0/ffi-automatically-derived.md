# [S] Use builtin_derived instead of is_automatically_derived in shares and dense

## Goal

Replace raw `tcx.is_automatically_derived(imp)` checks in `ffi/extract/src/collect.rs`'s `shares` (used by `clone_shares`) and `dense` bitwise-equality rules with `builtin_derived` (matching `leaf_impl`), so proc-macro derives that emit `#[automatically_derived]` with custom `Clone` or `PartialEq` logic (such as `derivative` or `educe`) are never silently miscompiled.

Non-goals: changing how `leaf_impl` proves built-in derives or altering `Arc`/`Rc` handle semantics for genuine built-in derives.

## Plan

Culprit PRs: [kixel-ai/rust2#430](https://github.com/kixel-ai/rust2/pull/430) (`shares` / `clone_shares`) and [kixel-ai/rust2#742](https://github.com/kixel-ai/rust2/pull/742) (`dense` bitwise equality).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ fix as an `m0` correctness blocker (rejected: deferring or filing as an issue).

- `ffi/extract/src/collect.rs`'s `leaf_impl` already documents that `#[automatically_derived]` proves nothing alone because any procedural macro or hand-written impl can emit it, and checks `builtin_derived` instead.
- Lift `builtin_derived` into a free helper taking `tcx` and `sysroot` (since `dense` is a nested free function inside `opaque` at `collect.rs:7400` without `&self`), and call it from both `shares` (`collect.rs:6286`) and `dense` (`collect.rs:7417`).
- Add a regression test in `ffi/fixtures/edge` with an `#[automatically_derived]` `PartialEq` impl that ignores a field (and an `#[automatically_derived]` `Clone` impl with observable behavior) and verify differential parity against native Rust.
