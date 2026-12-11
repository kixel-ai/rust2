# [S] Spike cross-host Tailscale incremental seed sync for vango

## Goal

Measure whether syncing zstd-compressed `main` `-C incremental` seed directories across Linux hosts over Tailscale (via [vangod](/quest/m0/vango-cache/remote-hub-and-s3.md) or an object endpoint) yields net positive end-to-end CPU and wall-time savings compared to local `17 ms` `FICLONE` reflink seeding from a host's own warm `main` build, and implement only if the measurement justifies transfer and storage cost.

Non-goals: modifying `vango`'s local CoW seed store in [seeded-incremental](/quest/m1/vango/seeded-incremental.md), or shipping cross-host sync without positive end-to-end savings.

## Plan

Split from [seeded-incremental](/quest/m1/vango/seeded-incremental.md) into `m2` on 2026-12-10 so local Linux `unshare -rm` + `FICLONE` lands in `m1` without waiting on cross-host network benchmarks.

- Cross-host incremental seeds only hit if `CARGO_HOME` and toolchain sysroot paths are also canonicalized inside the mount namespace (or hosts share identical Nix store paths via `quest/nixpkgs`).
- Measure zstd-compressed seed size, Tailscale transfer time, and host edit frequency against local `main` reflink seeding, recording a go/no-go verdict in [bench/build/README.md](/bench/build/README.md).

## Hosts

- linux - requires Linux mount namespaces and `bench/build` perf counters

## Required

- [Canonical-mount seeded incremental across local worktrees in vango](/quest/m1/vango/seeded-incremental.md) - provides the canonical mount namespace and local incremental seed store
