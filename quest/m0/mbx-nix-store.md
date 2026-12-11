# [XS] Verify mbx 2.0 /nix/store caching on wasm32 exports and drop stale caveats

## Goal

Re-measure both warm wasm32 `rust2-ffi` export rows (MIR sysroot under `RUST2_TS_SYSROOT` and `-Zbuild-std` with `RUST2_TS_SYSROOT=` cleared) on `mbx 2.0.0` (which already carries [jdx/mr-boxington#1028](https://github.com/jdx/mr-boxington/pull/1028) for `/nix/store` paths) and drop the stale `/nix/store` caveats from `ffi/README.md:28-31` and `bench/ffi/README.md:1148-1172`.

## Plan

- `jdx/mr-boxington` shipped `/nix/store` path keying in `v1.32.0` (`#1028`), and both hosts and the merge queue (`.github/workflows/queue-build.yml`, which runs the runner's `mbx` from `PATH`) are already on **`mbx 2.0.0`**; the hosted nightly installs the latest release. Obsolete `mbx 1.32` draft PR [kixel-ai/rust2#1339](https://github.com/kixel-ai/rust2/pull/1339) was closed on 2026-12-10 and this quest promoted to `m0`.
- Re-measure both web rows on a Nix Linux host:
  1. `just ffi bench` for the MIR sysroot row (with `RUST2_TS_SYSROOT` set), confirming the 104 wasm32 crates hit `mbx`.
  2. Cold then warm web export through `mbx`'s Cargo shim with `RUST2_TS_SYSROOT=` cleared for the `-Zbuild-std` row, confirming std's 13 crates hit `mbx`.
- Update `bench/ffi/README.md:1148-1172` with the new numbers and remove the stale `/nix/store` uncached caveat from `ffi/README.md:28-31`.

## Hosts

- linux - requires the Nix dev shell (`/nix/store` sysroot and std sources) and `just ffi bench`
