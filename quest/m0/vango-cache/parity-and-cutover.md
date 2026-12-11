# [S] Benchmark vango-cache parity against mbx 2.0 and prepare fleet cutover

## Goal

Prove `vangod` + `vango-shim` beats or matches stock Cargo + `mbx 2.0` on [the build-speed benchmark](/bench/build/README.md) and across `rust2` and `moq` workloads with zero flag-allowlist bypasses, <256 MiB daemon RSS, zero broken-blob 404s, and verified cross-worktree Linux incremental seeding; then file the fleet-cutover tracking issues in `kixel-ai/dotfiles` and `kixel-ai/swole` and remove `rust2`'s obsolete `mbx` workflow glue.

Non-goals: deploying `vangod` onto fleet hosts in `kixel-ai/dotfiles` or modifying `kixel-ai/swole` directly from this repository (tracked via cross-repo issues filed once parity passes here).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Defer filing `kixel-ai/dotfiles` and `kixel-ai/swole` cutover issues until `vangod` + `vango-shim` passes parity benchmarks in `rust2` (rejected: filing cross-repo cutover issues upfront before parity is measured).

Implementation:
- **Parity and performance matrix (recorded in [bench/build/README.md](/bench/build/README.md)):**
  - Compare `vango-shim` + `vangod` (local and remote HTTP/2) against stock Cargo + `mbx 2.0` on:
    1. `moq-relay` (`check`, `build`, `test-build`, fresh-worktree `edit-hub` with Linux CoW incremental seeding vs. `mbx`'s `1,157G` baseline),
    2. `rust2` all 4 driver binaries (`-Wl,-rpath,<nix-store>`), `rust2-ts` cold dependencies, `rust2-ffi` parallel `api_*` fixtures (zero scheduler deadlocks), and `trybuild` diagnostics,
    3. `-Wl,--threads=1` link CPU reduction (48 to 50% linker CPU win cached end-to-end), fused `cargo test --config 'build.rustc-workspace-wrapper="clippy-driver"'`, and `cargo-fuzz` (`-C passes=sancov-module`),
    4. Nix `/nix/store` sysroot + macOS `apple-sdk` links (on Linux and macOS hosts) and Windows MSVC/`lld-link` builds.
  - Record exact retired instructions, CPU time, wall time, hit/miss/bypass counts (asserting 0 flag-allowlist bypasses), `vangod` peak RSS (<256 MiB), and mean/p99 remote blob-get latency.
- **Cutover handoff:**
  - Once parity passes, file tracking issues (searching open issues first) in:
    - `kixel-ai/dotfiles`: deploy `vangod` on `nixos` (Tier 1 hub) and all hosts (`fedora`, `desktop`, `nixos`, `mini`, `kixtop`, `windows`), wire Nix sandbox socket sharing, switch agents/CI slots to `vango-shim`, and retire `mbx`, `mbx-cache`, PostgreSQL `mbx-cache-db`, `mbx-cache-prune.py`, and `mbx-cache-forward`.
    - `kixel-ai/swole`: switch `sim` cross-host caching from `mbx-cache` to `vangod` (since `swole test` folds into `vango test`).
  - Update `rust2`'s flake/justfiles/docs to use `vango-shim` where appropriate and retire any superseded `m0` `mbx` band-aid quests (`ci-setup-mbx`, `driver-mbx-shim`, `mbx-nix-store`) if not already finished.

## Hosts

- linux - runs [the build-speed benchmark](/bench/build/README.md) perf counters and Linux canonical mount namespace verification

## Required

- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - provides the drop-in Cargo/rustc/cc shim and Linux canonical tracing
- [HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend](/quest/m0/vango-cache/remote-hub-and-s3.md) - provides the remote HTTP/2 hub and S3/R2/B2 CI backend
