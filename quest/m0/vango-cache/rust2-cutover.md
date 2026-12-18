# [XS] Cut rust2 workflows over to vangod and vango-shim after fleet deployment

## Goal

Switch `rust2`'s flake dev shell, xtask's toolchain builder (`xtask/src/toolchain.rs`), and CI workflows (`.github/workflows/queue-build.yml`, hosted workflows with `vangod flush`) from `mbx` to `vango-shim` + `vangod` once `kixel-ai/dotfiles` has deployed `vangod` and `vango-shim` onto our fleet hosts and `public` merge-queue runners, closing `#1250`, `#1446`, and `#1549` on active workflows.

Non-goals: deploying `vangod` on fleet hosts (owned by `kixel-ai/dotfiles`) or benchmarking initial parity (owned by [parity-and-cutover](/quest/m0/vango-cache/parity-and-cutover.md)).

## Plan

- Wait until [parity-and-cutover](/quest/m0/vango-cache/parity-and-cutover.md) files the `kixel-ai/dotfiles` deployment issue and `dotfiles` confirms `vangod` + `vango-shim` are live alongside `mbx` on `public` merge-queue runners and dev hosts, so updating `.github/workflows/queue-build.yml` on `main` can never wedge the merge queue.
- Update `flake.nix`, `justfile`, `xtask/src/toolchain.rs`, `xtask/src/ffi.rs`, `xtask/src/bench/ffi.rs`, `.github/workflows/queue-build.yml`, and eligible GitHub-hosted workflows (adding `vangod flush` post-job on ephemeral runners) to use `vango-shim` + `vangod`.
- Put `vango` on PATH and measure per-action CPU and hit rates for [foreign actions](/vango/README.md#foreign-actions) in cold-worktree and merge-queue `just ffi test` and `just ts test` runs. Compare with the local-stamp baseline before deciding whether to deploy warm compiler workers.
- Verify live `just ci`, parallel `rust2-ffi` `api_*` fixtures (zero scheduler deadlocks, closing `#1446`), cold `rust2-ts` dependency hits (closing `#1250`), and cached driver builds with `-Wl,-rpath` (closing `#1549`).
- File the follow-up `kixel-ai/dotfiles` retirement issue (gated on remaining `mbx` consumers finishing cutover) to decommission `mbx`, `mbx-cache`, PostgreSQL `mbx-cache-db`, `mbx-cache-prune.py`, and `mbx-cache-forward`.

## Waiting

- kixel-ai/dotfiles: deploy `vangod` (Tier 1 hub on `nixos`, visibility- and trust-isolated host sockets) and `vango-shim` alongside `mbx` onto fleet hosts and `public` merge-queue runners while keeping `mbx-cache` and `MBX_*` exports active (issue to be filed and linked here by [parity-and-cutover](/quest/m0/vango-cache/parity-and-cutover.md)); verify `vango-shim` and `vangod status` succeed on `public` runners before merging this cutover PR.

## Required

- [Benchmark vango-cache parity against mbx 2.0 and file fleet cutover issues](/quest/m0/vango-cache/parity-and-cutover.md) - proves multi-OS parity and files the `kixel-ai/dotfiles` fleet deployment issue

## Closes

- [#1250](https://github.com/kixel-ai/rust2/issues/1250)
- [#1446](https://github.com/kixel-ai/rust2/issues/1446)
- [#1549](https://github.com/kixel-ai/rust2/issues/1549)
