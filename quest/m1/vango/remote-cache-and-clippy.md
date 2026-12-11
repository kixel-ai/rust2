# [M] Remote vangod cache wiring, clippy-driver replay, and bench/build parity in vango

## Goal

Wire `vango`'s DAG into [vangod](/quest/m0/vango-cache/remote-hub-and-s3.md)'s remote cache (wave-based DAG prefetch without prediction manifests), workspace `clippy-driver` diagnostic replay with warn-to-deny promotion, and `bench/build` cold/warm retired-instruction reporting so CI and agent hosts share warm artifacts and enforce `CARGO_BUILD_WARNINGS=deny` without rebuilding.

Non-goals: running `clippy-driver` in `--release` (which disables MIR opts), maintaining `mbx-cache` wire compatibility, or replacing `vango`'s core DAG scheduler.

## Plan

Split from [graph-and-cache](/quest/m1/vango/graph-and-cache.md) on 2026-12-10 so the core DAG lands first while remote caching and `clippy-driver` replay follow cleanly. Updated 2026-12-10 (maintainer, `/quest-plan` `vango-cache`): ✅ wire `vango` directly onto [vangod](/quest/m0/vango-cache/remote-hub-and-s3.md)'s HTTP/2 + S3 remote cache instead of maintaining `mbx-cache` compatibility (rejected: keeping `mbx-cache` protocol compatibility).

- Use `vango`'s resolved DAG to prefetch remote actions in waves without `Cargo.lock` prediction manifests: batch-fetch all statically known actions (those with no pending `build.rs` outputs) upfront, then batch-fetch downstream actions as predecessor `build.rs` runs complete or restore from cache and emit their cfgs, link arguments, and generated files.
- Support a workspace lint driver (`clippy-driver` in dev/test builds, matching `moq` and `rust2`'s `RUSTC_WORKSPACE_WRAPPER` + `CARGO_BUILD_WARNINGS=deny` flow; never in `--release`) by reusing `vango-cache`'s raw JSON diagnostic capture and post-compile warn-to-deny replay helper from [daemon-cas](/quest/m0/vango-cache/daemon-cas.md) so agent warn runs and CI deny runs share one cache key.
- Verify bit-for-bit test parity on `moq-relay` and `rust2`, and record cold/warm retired instructions in [the build-speed benchmark](/bench/build/README.md).

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the `vango` DAG scheduler and local cache integration
- [Persistent vangod local daemon, refcounted CAS, and in-flight dedup](/quest/m0/vango-cache/daemon-cas.md) - provides `vango-cache`'s raw JSON diagnostic format and post-compile warn-to-deny replay helper
- [HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend](/quest/m0/vango-cache/remote-hub-and-s3.md) - provides the remote `vangod` HTTP/2 hub and S3/R2/B2 CI backend
