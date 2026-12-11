# [S] Benchmark vango-cache parity against mbx 2.0 and file fleet cutover issues

## Goal

Prove `vangod` + `vango-shim` beats or matches stock Cargo + `mbx 2.0` on [the build-speed benchmark](/bench/build/README.md) and across Linux, macOS, and Windows workloads (`moq` and `rust2`) with zero flag-allowlist bypasses, <256 MiB daemon RSS, zero broken-blob 404s, and verified cross-worktree Linux incremental seeding; then file the fleet-deployment tracking issues in `kixel-ai/dotfiles` and `kixel-ai/swole` (leaving `rust2`'s active `mbx` workflow glue intact until [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md) runs after fleet deployment).

Non-goals: deploying `vangod` onto fleet hosts in `kixel-ai/dotfiles`, modifying `kixel-ai/swole` directly from this repository, or removing `rust2`'s `queue-build.yml` / flake `mbx` glue before fleet runners have `vangod` installed (owned by [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Defer filing `kixel-ai/dotfiles` and `kixel-ai/swole` cutover issues until `vangod` + `vango-shim` passes parity benchmarks in `rust2` (rejected: filing cross-repo cutover issues upfront before parity is measured).

Implementation:
- **Multi-OS parity and performance matrix (recorded in [bench/build/README.md](/bench/build/README.md)):**
  - Run Linux perf-counter benchmarks on a Linux host plus macOS (`mini` or `kixtop`) and Windows parity verification (leave `## Hosts` unconstrained so every platform row is measured before filing fleet cutover):
    1. Linux `moq-relay` (`check`, `build`, `test-build`, fresh-worktree `edit-hub` with Linux CoW incremental seeding vs. `mbx`'s `1,157G` baseline),
    2. Linux `rust2`: all 4 driver binaries (`-Wl,-rpath,<nix-store>`), `rust2-ts` cold dependencies (including browser-root translator callback), `rust2-ffi` parallel `api_*` fixtures (zero scheduler deadlocks), and `trybuild` diagnostics,
    3. `-Wl,--threads=1` link CPU reduction (48 to 50% linker CPU win cached end-to-end), fused `cargo test --config 'build.rustc-workspace-wrapper="clippy-driver"'`, `wasm32-wasip1` direct `rust-lld`, and `cargo-fuzz` (`-C passes=sancov-module`),
    4. macOS Nix `apple-sdk` links (`ld64 -dependency_info`, cross-worktree hits) and Windows MSVC/`lld-link` builds (cross-worktree hits).
  - Record exact retired instructions, CPU time, wall time, hit/miss/bypass counts (asserting 0 flag-allowlist bypasses), `vangod` peak RSS (<256 MiB), and mean/p99 remote blob-get latency.
- **Fleet cutover handoff (expand before contract; no premature `mbx` retirement or `queue-build.yml` edit):**
  - Before any host that runs `just ci` gets `vangod --system`, give `vango-shim`'s `missing_daemon_compiles_locally` test a system socket directory of its own: it hides only the single-user socket, so on such a host it would reach `/run/vango` and commit fixture results into the real agent namespace ([kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605) review).
  - Once all platform rows pass, file tracking issues (searching open issues first) in:
    - `kixel-ai/dotfiles` (deployment issue): deploy `vangod` on `nixos` (Tier 1 hub) and all hosts (`fedora`, `desktop`, `nixos`, `mini`, `kixtop`, `windows`), wire visibility- and trust-isolated `/run/vango/` Nix sandbox sockets, and install `vango-shim` onto agents and `public`/`private` CI slots **alongside** existing `mbx`, `mbx-cache`, and `ci-slot`'s `MBX_*` exports (keeping `mbx` and `mbx-cache` running until every repo's merge queue switches off it).
    - `kixel-ai/swole`: switch `sim` cross-host caching from `mbx-cache` to `vangod` (since `swole test` folds into `vango test`).
  - Link the filed `kixel-ai/dotfiles` deployment issue in [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)'s `## Waiting` so `rust2`'s merge queue cuts over only after `vangod` is live alongside `mbx`, and [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md) files the follow-up `kixel-ai/dotfiles` `mbx` retirement issue once active workflows are verified on `vangod`.

## Required

- [Linux canonical mounts, seccomp read tracing, and incremental seeds for vango-shim](/quest/m0/vango-cache/shim-and-tracing.md) - provides Linux canonical tracing and seeded incremental
- [Cache build-script runs and HOST_CC/HOST_CXX compiles in vango-shim](/quest/m0/vango-cache/build-scripts.md) - caches `-sys` crates' native builds
- [Forward rust2-ts's unselected crates to an outer vango-shim](/quest/m0/vango-cache/driver-forwarding.md) - caches `rust2-ts` cold dependencies
- [Verify vango-shim on macOS and track MSVC link inputs on Windows](/quest/m0/vango-cache/macos-windows-links.md) - provides the macOS and Windows rows
- [Commit vango-shim results off Cargo's critical path](/quest/m0/vango-cache/async-commit.md) - removes the cold-build overhead parity measures
- [HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend](/quest/m0/vango-cache/remote-hub-and-s3.md) - provides the remote HTTP/2 hub and S3/R2/B2 CI backend
