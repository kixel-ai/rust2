# [S] Reduce macOS build time in Vango's cross-target and explain tests

## Goal

Reduce repeated fixture work in [Vango's build tests](/vango/crates/vango/tests/build.rs). During [shim validation](https://github.com/kixel-ai/rust2/pull/1840) on macOS arm64, nextest marked `cross_compiles_target_units_only` slow in both runs (31.069 and 35.593 seconds) and `explain_builds` in one (25.659 and 31.408 seconds).

## Plan

Measure the fixture commands separately and in the full lane. Remove redundant builds or shrink the fixture while preserving host and wasm placement, Cargo parity, and the cold and warm observations that explain compares. Report before and after on the same host.

## Hosts

- macos
