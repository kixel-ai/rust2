# [S] Attribute crate2nix's remaining 13% over cargo-mbx

## Goal

Explain where moq's crate2nix release builds still spend 13% more instructions than `cargo-mbx` after [moq-dev/moq#11507](https://github.com/moq-dev/moq/pull/11507) split host crates out (13677G against 12133G in [`just bench-nix`](/bench/build/README.md#nix-builds-for-moq), +7% on `clean` and +22% on `second-package`), and land the fix the attribution points to or record why the rest is the price of a derivation per crate.

## Plan

[kixel-ai/rust2#1737](https://github.com/kixel-ai/rust2/pull/1737) measured the split at 3.4% of crate2nix's total, a quarter of the gap. Split each crate2nix build's instructions into rustc and everything else (stdenv's phases, `buildRustCrate`'s configure and install, the build-script runs) by counting a crate derivation's rustc alone (`perf stat` over the sandboxed build, or `RUSTC_WRAPPER`-style accounting), then compare rustc's share against cargo-mbx's per-crate rustc time. `second-package`, where cargo-mbx restores 245 crates and still compiles 265, is the scenario to explain first. Measure with `just bench-nix --patch` at the pin until the moq fix is pinned.

## Role

- advice

## Hosts

- linux - requires Nix and `bench/build` perf counters

## Waiting

- Maintainer: crate2nix release builds are 13% over cargo-mbx after the host split (+7% clean, +22% second package). Attribute and chase the rest, or accept it?
  - Attribute it (Recommended) - a quarter of the gap closed with one fix; the rest is unexplained, and the second-package +22% is the largest single cost
  - Accept the gap - the Nix store cache already serves most release builds, so the remaining cost lands only on cold or edited crates

## Related

- [Optimized third-party dependency defaults in vango](/quest/m1/vango/dependency-opt-defaults.md) - host vs target optimization profiles in `vango`
