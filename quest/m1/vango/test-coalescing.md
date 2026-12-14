# [M] Same-package integration test coalescing in vango

## Goal

`vango test` compiles eligible same-package `tests/*.rs` targets as one harness crate, with test results matching stock Cargo's on `moq` and `rust2`, and keeps any target the skip rules name as its own crate.

## Plan

Decided 2026-12-12 (maintainer, /quest-run): measure on moq first after unified linking. The earlier `rust2-ffi` spike predates manual consolidation.

Decided 2026-12-13 (maintainer, [PR #1715](https://github.com/kixel-ai/rust2/pull/1715#issuecomment-7675238584)): remeasure on a project that hasn't consolidated its tests by hand, since moq already merged its test targets.

[test_coalescing.py](/bench/build/test_coalescing.py) measures both corpora the same way. The results and their explanation are in [bench/build/README.md](/bench/build/README.md#test-coalescing).

- [Pinned moq](https://github.com/moq-dev/moq/commit/142b03bd5c8360444750872223b03db04b106978) still has one eligible pair, `kio-macros`'s `machine` and `wrapper`. It saves about 0.1 compile and 0.13 link CPU-s. moq's other multi-file targets already gather their modules under one root that the modules reach through `crate::`. The rest install a `#[global_allocator]`, call `current_exe`, or relaunch themselves (`kio-macros`'s `ui`).
- [tokio 1.54.1](https://github.com/tokio-rs/tokio/commit/b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8) is moq's locked version and keeps one file per target (quinn has only two targets). 179 of its 187 targets are eligible under `--features full`. Coalescing saves **23 of 75 compile CPU-s (31%)**, split evenly between frontend and backend, and 18 link CPU-s that vango's unified link already saves. Own objects shrink only 17%, which is all a unified link would still gain.
- In one process, 238 of tokio's 1398 tests fail and pass alone, from leftover threads exhausting spawns and a shared panic hook. Coalesced tests therefore need a process per original target. An edit to one test file recompiles the whole group (40-57 CPU-s against a median 0.25), and the group's 10-16 CPU-s frontend runs serially in one rustc.
- A real link of the moq pair passed all 17 tests, but `--exact awaits_the_poll` silently ran zero because the harness added `wrapper::`. Proceeding requires preserving unprefixed names, per-target processes, launch entries and verdicts, isolating global state and dependency constructors, and handling Clippy's `duplicate_mod` and cross-worktree cache keys.

Split from single-binary test linking in [PR #1662](https://github.com/kixel-ai/rust2/pull/1662), which links compatible test targets into one binary per group (see [vango/README.md](/vango/README.md#build-with-vango)) but still compiles each target as its own crate.

- Coalesce only integration targets whose manifest settings are identical (`required-features`, `harness = true`, `edition`, `test`), as one module per file under a generated crate root, and keep as a separate harness crate any target that:
  - carries crate-level `#![...]` attributes (`#![feature]`, `#![recursion_limit]`, `#![no_std]`), `#[global_allocator]`, `crate::` references, `extern crate`, `#[macro_export]`, or conflicting `mod common;` roots; or
  - introspects `current_exe()` or exact test names (e.g. `ffi/tests/thread.rs` invoking itself with `--list` / `--exact wake_schedules_drain`), unless coalescing preserves unprefixed names and `--exact` filters.
- Coalesced tests gain their file's module as a name prefix; `CARGO_CRATE_NAME`, `module_path!()`, and snapshot names keyed on them change too, so the skip rules must cover every such observable difference the corpus hits.
- Spike results (2026-12-09): **-29.2% CPU** across all 11 `rust2-ffi` integration tests (`92.75s -> 65.71s`; **-52.9%** across the 10 non-`fixtures` suites) and **-50.7%** on `cargo-swole` (`2.11s -> 1.04s`). Verify exact test-result parity against stock Cargo on `moq` and `rust2`.

## Hosts

- linux - measured against the unified ELF test binaries
