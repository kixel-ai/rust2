# [M] Remote mbx-compatible cache, clippy-driver replay, and bench/build parity in vango

## Goal

Add `mbx`-compatible remote cache sharing, workspace `clippy-driver` diagnostic replay with warn-to-deny promotion, and `bench/build` cold/warm retired-instruction reporting to `vango` so CI and agent hosts share warm artifacts and enforce `CARGO_BUILD_WARNINGS=deny` without rebuilding.

Non-goals: running `clippy-driver` in `--release` (which disables MIR opts), or replacing `vango`'s core DAG scheduler.

## Plan

Split from [graph-and-cache](/quest/m1/vango/graph-and-cache.md) on 2026-12-10 so the core DAG lands first while remote caching and `clippy-driver` replay follow cleanly.

- Reuse `mbx`'s remote cache protocol or store format where practical so CI and agent hosts share warm artifacts without maintaining two caches.
- Support a workspace lint driver (`clippy-driver` in dev/test builds, matching `moq` and `rust2`'s `RUSTC_WORKSPACE_WRAPPER` + `CARGO_BUILD_WARNINGS=deny` flow; never in `--release`) by caching diagnostics alongside artifacts and replaying them with warn-to-deny promotion so agent warn runs and CI deny runs share one cache key.
- Verify bit-for-bit test parity on `moq-relay` and `rust2`, and record cold/warm retired instructions in [the build-speed benchmark](/bench/build/README.md).

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the `vango` DAG scheduler and local cache store
