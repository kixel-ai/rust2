# [M] Substitute the MIR sysroot and Hermes from a Nix binary cache in hosted CI

## Goal

Hosted CI and nightly jobs using `.github/actions/nix/action.yml` substitute `rust2-ts-std` (the `wasm32` MIR sysroot) and `hermes` from a public signed Nix binary cache instead of compiling them from source on every runner.

Non-goal: exposing cache-write credentials to untrusted or outside-contributor workflows.

## Plan

`.github/actions/nix/action.yml` installs Nix with no substituter or binary cache configuration. As a result, roughly 18 nightly jobs rebuild `rust2-ts-std` from scratch (`flake.nix`'s `-Zbuild-std=core,alloc,std,panic_abort` for `wasm32-unknown-unknown` and `wasm32-wasip1`), and 3 arm64 jobs (`ffi`, `ffi-react-native-host`, `ffi-bench`) compile C++ Hermes from source on every run, even though local hosts already substitute the dev shells from a binary cache.

- Wire `.github/actions/nix/action.yml` as a read-only consumer of the public signed Nix binary cache (substituter URL + trusted public key).
- Ensure the cache is populated for the `flake.lock` inputs (`x86_64-linux` and `aarch64-linux` `rust2-ts-std`, `hermes`, and dev shells) from trusted `main`-only or host-side infrastructure without exposing push secrets to untrusted PR runs.
- Verify in a hosted workflow run that `nix develop` substitutes both `rust2-ts-std` and `hermes` instead of building them locally, and measure the wall-time and CPU-time savings across `nightly.yml`, `valgrind.yml`, and `check.yml`.

## Closes

- [#1205](https://github.com/kixel-ai/rust2/issues/1205)
