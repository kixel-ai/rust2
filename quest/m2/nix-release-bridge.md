# [S] Benchmark moq's patched crate2nix release builds against cargo-mbx

## Goal

Restore a rerunnable Nix release benchmark measuring `moq`'s current patched `nix/crates.nix` (`crate2nix`) release builds (`moq-relay`, `moq-cli`) against `cargo-mbx` across `clean`, `second-package`, `edit-hub`, and `lock-bump`, update [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq) with current numbers, and report whether the remaining instruction/maintenance gap justifies widening `vango` into release/Nix builds, fixing only `hostKeys` in `moq/nix/crates.nix`, or revisiting `crane-mbx`.

Non-goals: widening `vango` into release/Nix builds or weakening Nix sandbox reproducibility before measuring the post-overlay numbers, or migrating `rust2` itself (which does not use `crate2nix`).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ run the measurement first instead of blocking on a pre-measurement maintainer decision (matching the repo's measure-before-deciding rule); file a follow-up quest with a maintainer decision only if the fresh numbers show a material gap worth acting on.

Historical October baseline in [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq) (`moq` `011402e`, before `moq/nix/crates.nix:95-150` added `-C opt-level=0` for proc-macros/`build.rs` and `-C linker-plugin-lto` for fat-LTO deps): `crane` `14,756G`, unpatched `crate2nix` `14,538G`, `crane-mbx` `9,894G`, `cargo-mbx` `9,692G`.

- Restore a rerunnable Nix release benchmark script (replacing deleted `just bench-nix`) measuring `moq`'s current `nix/crates.nix` release builds (`moq-relay`, `moq-cli`) against `cargo-mbx` across `clean`, `second-package`, `edit-hub`, and `lock-bump`.
- Record the fresh numbers and residual gaps (shared `hostKeys` derivations, Nix sandbox bypassing `mbx`, and `rs/Cargo.nix` upkeep) in [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq), opening a follow-up decision quest only if a material gap remains.

## Hosts

- linux - requires Nix and `bench/build` perf counters

## Related

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - core `vango` DAG and cache engine if a follow-up release bridge is chosen
- [Unified host/target profiles and panic=abort builds in vango](/quest/m1/vango/profiles-and-abort.md) - host vs target optimization profiles in `vango`
- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - parent `vango` dev/test epic
