# [S] Spike cross-host Tailscale incremental seed sync for vango

## Goal

Measure whether syncing zstd-compressed `main` `-C incremental` seed directories across Linux hosts over Tailscale (via [vangod](/vango/README.md#remote-cache) or an object endpoint) yields net positive end-to-end CPU and wall-time savings compared to local `17 ms` `FICLONE` reflink seeding from the host's own seeds (the recent observation sharing the most inputs, as shim-and-tracing selects them; earlier warm-`main` numbers stay as context), and implement only if the measurement justifies transfer and storage cost.

Non-goals: modifying how [shim-and-tracing](/quest/m0/vango-cache/shim-and-tracing.md) stores local seeds as `vangod` results or `vango`'s DAG wiring in [seeded-incremental](/quest/m1/vango/seeded-incremental.md), or shipping cross-host sync without positive end-to-end savings.

## Plan

Split from [seeded-incremental](/quest/m1/vango/seeded-incremental.md) into `m2` on 2026-12-10 so local Linux `unshare -rm` + `FICLONE` lands in `m0`/`m1` without waiting on cross-host network benchmarks.

- Cross-host incremental seeds only hit if `CARGO_HOME` and toolchain sysroot paths are also canonicalized inside the mount namespace (or hosts share identical Nix store paths via `quest/nixpkgs`).
- Measure zstd-compressed seed size, Tailscale transfer time, and host edit frequency against that local seed selection, recording a go/no-go verdict in [bench/build/README.md](/bench/build/README.md).

## Hosts

- linux - requires Linux mount namespaces and `bench/build` perf counters

## Required

- [Linux canonical mounts and incremental seeds for vango-shim](/quest/m0/vango-cache/shim-and-tracing.md) - provides the reusable Linux canonical mount namespace in `vango-cache` and local incremental seeds stored as `vangod` results
- [Canonical-mount seeded incremental across local worktrees in vango](/quest/m1/vango/seeded-incremental.md) - wires `vango`'s stable build-unit IDs and runtime mount contract onto those seeds
