# [S] Ship zlib-rs's WASM module with the rust2-ts flake package

## Goal

The flake's `rust2-ts` translates flate2's streams with no environment set, as moq's
`ts` consumer runs it.

## Plan

[PR #1654](https://github.com/kixel-ai/rust2/pull/1654) reads zlib-rs's WASM module and
its binding from the directory `RUST2_TS_FLATE` names, which `just ts flate` builds
locally. Add a `rust2-ts-flate` derivation that runs the flake's `rust2-ffi` on
`nightly/ts/flate` for `wasm32-wasip1` and builds the export's `web` feature offline,
then wrap `rust2-ts` with `--set-default RUST2_TS_FLATE` naming its module. Vendor the
export's dependencies from a lockfile kept beside the facade and checked against what
rust2-ffi generates, so a stale one fails `just ci`. Ship `@rust2/std`, which the binding
imports, the same way, and have the fixture tests read the derivation's layout.

## Related

- [DEFLATE](https://github.com/kixel-ai/rust2/pull/1654) - the mapping this packages
