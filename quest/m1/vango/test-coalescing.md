# [M] Same-package integration test coalescing in vango

## Goal

`vango test` compiles eligible same-package `tests/*.rs` targets as one harness crate, with test results matching stock Cargo's on `moq` and `rust2`, and keeps any target the skip rules name as its own crate.

## Plan

Split from single-binary test linking in [PR #1662](https://github.com/kixel-ai/rust2/pull/1662), which links compatible test targets into one binary per group (see [vango/README.md](/vango/README.md#build-with-vango)) but still compiles each target as its own crate.

- Coalesce only integration targets whose manifest settings are identical (`required-features`, `harness = true`, `edition`, `test`), as one module per file under a generated crate root, and keep as a separate harness crate any target that:
  - carries crate-level `#![...]` attributes (`#![feature]`, `#![recursion_limit]`, `#![no_std]`), `#[global_allocator]`, `crate::` references, `extern crate`, `#[macro_export]`, or conflicting `mod common;` roots; or
  - introspects `current_exe()` or exact test names (e.g. `ffi/tests/thread.rs` invoking itself with `--list` / `--exact wake_schedules_drain`), unless coalescing preserves unprefixed names and `--exact` filters.
- Coalesced tests gain their file's module as a name prefix; `CARGO_CRATE_NAME`, `module_path!()`, and snapshot names keyed on them change too, so the skip rules must cover every such observable difference the corpus hits.
- Spike results (2026-12-09): **-29.2% CPU** across all 11 `rust2-ffi` integration tests (`92.75s -> 65.71s`; **-52.9%** across the 10 non-`fixtures` suites) and **-50.7%** on `cargo-swole` (`2.11s -> 1.04s`). Verify exact test-result parity against stock Cargo on `moq` and `rust2`.

## Hosts

- linux - measured against the unified ELF test binaries
