# [L] Build all rust2-ts package fixtures without a prebuilt sysroot

## Goal

The scheduled Packages lane passes the full rust2-ts fixture suite with a cold user cache and again with the populated cache, including flate and both wasm-bindgen dependency graphs.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Find the first incompatible compiler input on each path. The flate `E0460` for `core` used by `flate2` and the bindgen failure may have different causes.

Reproduce [Packages](https://github.com/kixel-ai/rust2/actions/runs/49857539697/job/153633212911) on Linux ARM64. After `nix build .#ts .#ffi`, run `nix develop --command env RUST2_SYSROOT= XDG_CACHE_HOME="$cache" just ts test --test fixtures` with a new absolute cache directory. Compare with an uncached control using clean targets and no compiler-cache reuse before attributing either failure to a cache. Hold the differential salt fixed.

In `nightly/ts/tests/fixtures.rs`, follow `prebuild`'s concurrent flate FFI export and glue build for `wasm32-wasip1` alongside native preparation and `prepare_bindgen`'s wrapped checks for `wasm32-unknown-unknown`. Capture the actual compiler, target, effective sysroot, profile, dependency paths and producers of `core`, `flate2` and restored metadata on each invocation. Check these against `resolve_cached` in `nightly/driver/launch/src/sysroot.rs`, whose key includes compiler version, target, crates and profile, and the step and compiler-cache keys.

Correct the first wrong invocation or incompatible reuse on each failing path. Require compiler, target and sysroot compatibility for reuse. Exercise the demonstrated mismatch as a regression and rerun the full concurrent lane cold then warm with normal caching, without skipping fixtures, clearing caches between runs or supplying the flake sysroot.

## Hosts

- linux - the job uses XDG user caches
- aarch64 - reproduce the Packages runner
- nix - build and exercise the package outputs

## Closes

- [#1981](https://github.com/kixel-ai/rust2/issues/1981)
