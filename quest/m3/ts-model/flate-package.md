# [M] Ship zlib-rs's WASM module as an npm package dependency of translations

## Goal

`rust2-ts` translates flate2's streams with no environment set, as moq's `ts` consumer runs
it, and the translation gets the zlib-rs WASM module by depending on an npm package.

## Plan

Decided 2026-12-12 (maintainer): ✅ a consumer gets the DEFLATE runtime as a normal npm package dependency, never through a `RUST2_TS_FLATE` environment path, and `rust2-ts` needs no environment variable or config key for it (rejected: a Nix derivation plus a `rust2-ts` wrapper setting `RUST2_TS_FLATE`).

[PR #1654](https://github.com/kixel-ai/rust2/pull/1654) reads zlib-rs's WASM module and
its binding from the directory `RUST2_TS_FLATE` names, which `just ts flate` builds
locally. Replace that with the export's `web/` npm package, which rust2-ffi already makes
from `nightly/ts/flate` for `wasm32-wasip1`: publish it beside `@rust2/std`, which the binding
imports, and have a translation import it from `rs/flate/load.ts` as a dependency. `load()`
checks the package's zlib-rs version against the driver's pin. Delete `RUST2_TS_FLATE`, the
copy and `.wasm` cleanup code in program.rs, and the flake wrapper idea, and have the fixture
tests resolve the package like a consumer does.

## Related

- [DEFLATE](https://github.com/kixel-ai/rust2/pull/1654) - the mapping this packages
