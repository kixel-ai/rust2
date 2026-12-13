# [M] Same-package integration test coalescing in vango

## Goal

`vango test` compiles eligible same-package `tests/*.rs` targets as one harness crate, with test results matching stock Cargo's on `moq` and `rust2`, and keeps any target the skip rules name as its own crate.

## Plan

Decided 2026-12-12 (maintainer, /quest-run): measure on moq first after unified linking. The earlier `rust2-ffi` spike predates manual consolidation.

On 2026-12-13, [pinned moq](https://github.com/moq-dev/moq/commit/142b03bd5c8360444750872223b03db04b106978) had one eligible pair in [the benchmark packages](/bench/build/corpus.toml). Cargo metadata lists three flat `tests/*.rs` targets in `kio-macros`, but `ui` uses `test_env::Env::isolate` to relaunch itself by exact name. Both flat `moq-net` targets have crate attributes and `group_charge` also installs a counting allocator. Other packages have at most one flat target. Outside the benchmark, `moq-gst` needs separate processes for its global tracing subscriber and plugin registration.

- `kio-macros`'s `machine` and `wrapper` took **284 ms CPU separately, 215 ms together**, saving **69 ms (24%)**. For scale, that is about 0.02% of [the published 340 CPU-s cold vango build](/bench/build/README.md#vango-against-cargo), a separate measurement. Even including `ui` would save only 106 ms (334 to 229 ms, rounded independently).
- [Reproduction](https://github.com/kixel-ai/rust2/pull/1715) used stock rustc 1.98.1 on x86-64 Linux with `kio-macros` test dependencies built once, then `--test --edition=2024 -Cdebuginfo=line-tables-only --emit=dep-info,link -Clinker=true` on each root and generated `#[path]` modules. Medians of seven rotating rounds sum user and system CPU across the separate compiles before taking the median. This isolates non-incremental compile CPU and credits no link savings or dispatch overhead.
- A real link passed all 17 tests, but `--exact awaits_the_poll` silently ran zero because the harness added `wrapper::`. Proceeding requires preserving unprefixed names, per-target processes, launch entries and verdicts, isolating global state and dependency constructors, and handling Clippy's `duplicate_mod` and cross-worktree cache keys.

Split from single-binary test linking in [PR #1662](https://github.com/kixel-ai/rust2/pull/1662), which links compatible test targets into one binary per group (see [vango/README.md](/vango/README.md#build-with-vango)) but still compiles each target as its own crate.

- Coalesce only integration targets whose manifest settings are identical (`required-features`, `harness = true`, `edition`, `test`), as one module per file under a generated crate root, and keep as a separate harness crate any target that:
  - carries crate-level `#![...]` attributes (`#![feature]`, `#![recursion_limit]`, `#![no_std]`), `#[global_allocator]`, `crate::` references, `extern crate`, `#[macro_export]`, or conflicting `mod common;` roots; or
  - introspects `current_exe()` or exact test names (e.g. `ffi/tests/thread.rs` invoking itself with `--list` / `--exact wake_schedules_drain`), unless coalescing preserves unprefixed names and `--exact` filters.
- Coalesced tests gain their file's module as a name prefix; `CARGO_CRATE_NAME`, `module_path!()`, and snapshot names keyed on them change too, so the skip rules must cover every such observable difference the corpus hits.
- Spike results (2026-12-09): **-29.2% CPU** across all 11 `rust2-ffi` integration tests (`92.75s -> 65.71s`; **-52.9%** across the 10 non-`fixtures` suites) and **-50.7%** on `cargo-swole` (`2.11s -> 1.04s`). Verify exact test-result parity against stock Cargo on `moq` and `rust2`.

## Hosts

- linux - measured against the unified ELF test binaries
