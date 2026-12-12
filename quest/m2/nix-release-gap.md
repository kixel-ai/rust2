# [S] Close moq's crate2nix release-build gap to cargo-mbx

## Goal

Act on the gap [`just bench-nix`](/bench/build/README.md#nix-builds-for-moq) measured on 2026-12-12 (from [kixel-ai/rust2#1670](https://github.com/kixel-ai/rust2/pull/1670)): `moq`'s per-crate crate2nix release builds (`moq-relay`, `moq-cli`) retire 17% more instructions than `cargo-mbx` across `clean`, `second-package`, `edit-hub`, and `lock-bump` (14154G against 12085G), 15% on a clean build and 26% on the second package. Rerun `just bench-nix` after the fix and record the new numbers there.

## Plan

Maintainer decision (2026-12-12): fix `hostKeys` in moq, tracked as [moq-dev/moq#11415](https://github.com/moq-dev/moq/issues/11415) (rejected: widening vango into release/Nix builds, revisiting crane-mbx, accepting the gap).

The likely cause, which the benchmark does not vary, is `hostKeys` in `moq/nix/crates.nix`: crate2nix gives a crate one derivation for host and target, and the host set spans the whole workspace, so 185 of `moq-relay`'s 288 crate derivations compile to opt-level 3 machine code where cargo compiles the target copy to bitcode alone and a host copy, only where that package needs one, at opt-level 0. Edits and lockfile bumps invalidate about as many crates either way (within 7%), so the gap is per-crate cost, not cache invalidation.

Open a `moq-dev/moq` PR closing that issue: split each host crate into its own host derivation at opt-level 0 (as cargo's `build-override`) and keep the target derivation bitcode-only, or at least narrow `hostKeys` to each root's own build-script and proc-macro closure. Then measure with `just bench-nix`. Measure the fix alone: either patch `nix/crates.nix` locally at `bench/build/nix.toml`'s pin, or bump the pin first to the fix's parent and rerun, then to the fix, since numbers across a pin bump do not compare.

## Hosts

- linux - requires Nix and `bench/build` perf counters

## Related

- [Optimized third-party dependency defaults in vango](/quest/m1/vango/dependency-opt-defaults.md) - host vs target optimization profiles in `vango`
