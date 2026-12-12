# [S] Close moq's crate2nix release-build gap to cargo-mbx

## Goal

Act on the gap [`just bench-nix`](/bench/build/README.md#nix-builds-for-moq) measured on 2026-12-12 (from [kixel-ai/rust2#1670](https://github.com/kixel-ai/rust2/pull/1670)): `moq`'s per-crate crate2nix release builds (`moq-relay`, `moq-cli`) retire 17% more instructions than `cargo-mbx` across `clean`, `second-package`, `edit-hub`, and `lock-bump` (14154G against 12085G), 15% on a clean build and 26% on the second package. Rerun `just bench-nix` after the chosen change and record the new numbers there.

## Plan

The likely cause, which the benchmark does not vary, is `hostKeys` in `moq/nix/crates.nix`: crate2nix gives a crate one derivation for host and target, and the host set spans the whole workspace, so 185 of `moq-relay`'s 288 crate derivations compile to opt-level 3 machine code where cargo compiles the target copy to bitcode alone and a host copy, only where that package needs one, at opt-level 0. Edits and lockfile bumps invalidate about as many crates either way (within 7%), so the gap is per-crate cost, not cache invalidation.

If the `hostKeys` fix is chosen, file it as a `moq-dev/moq` issue (the code lives there): split each host crate into its own host derivation at opt-level 0 (as cargo's `build-override`) and keep the target derivation bitcode-only, or at least narrow `hostKeys` to each root's own build-script and proc-macro closure, then measure with `just bench-nix`. Measure the fix alone: either patch `nix/crates.nix` locally at `bench/build/nix.toml`'s pin, or bump the pin first to the fix's parent and rerun, then to the fix, since numbers across a pin bump do not compare.

## Hosts

- linux - requires Nix and `bench/build` perf counters

## Waiting

- Maintainer: moq's crate2nix release builds cost 17% more instructions than cargo through mbx (14154G against 12085G over four scenarios at moq 1a0f186), mostly because `nix/crates.nix` compiles every crate any workspace build script or proc macro reaches to optimized machine code (185 of moq-relay's 288 crates). What should close it?
  - Fix `hostKeys` in moq (Recommended) - a moq-only change to `nix/crates.nix`, splitting host derivations to opt-level 0 and keeping target ones bitcode-only, which targets the measured cause and keeps the Nix store as the cache
  - Widen vango into release/Nix builds - a large new surface to close a 17% gap whose cause a moq-side fix addresses
  - Revisit crane-mbx - moq dropped crane, and mbx inside the Nix sandbox needs a store mounted past the sandbox's reproducibility
  - Accept the gap - leave crate2nix as it is and delete this quest

## Related

- [Build Cargo workspaces directly with vango over stock rustc](/vango/README.md) - the vango engine, if widening it is chosen
- [Unified host/target profiles and panic=abort builds in vango](/quest/m1/vango/profiles-and-abort.md) - host vs target profiles in vango
