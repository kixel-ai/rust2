# [M] Remove the slow phase in Linux numbers and iterators fixtures

## Goal

The full Linux rust2-ts suite spends less time in the measured bottleneck for `lang::numbers` and `lang::iters` while checking the same inputs and outputs.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Prove repeatability before optimizing. A single cold run near the slow threshold does not locate the bottleneck.

Compare repeated cold and warm full-lane runs with the two focused fixtures on the same toolchain. Measure native compilation in `Build::prepare` during the prebuild that `xtask/src/ts.rs` runs before nextest. In `nightly/ts/tests/fixtures.rs`, `native` checks the prepared artifact. Time translation, snapshots, caller preparation, strict type-checking and differential execution separately in `lang`. Distinguish CPU from shared build, cache and scheduler waits. Record rerunnable commands and variance, including WSL where available.

Remove the demonstrated duplicate work or blocking dependency at its source. Repeat the whole-suite comparison, including the critical path and unaffected fixtures. Retain every generated snapshot, caller, negative type check, random input and nextest threshold.

## Hosts

- linux - full TS suite and focused runs

## Closes

- [#1948](https://github.com/kixel-ai/rust2/issues/1948)
