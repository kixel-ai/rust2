# [S] Retire rust2-ts's stock flate2 lowering and RUST2_TS_FLATE

## Goal

Delete `rust2-ts`'s special-case `flate2` lowering, `RUST2_TS_FLATE`, the `nightly/ts/flate`
FFI facade, and `sh/dispatch.sh`'s `interop` module once `moq-net` switches to the new
zlib crate/module, leaving `rust2-ts` with zero `flate2`-specific compiler code and zero
CI coupling to `rust2-ffi`.

## Plan

Once the zlib crate/module is published, `moq-net` migrates off `flate2`
([moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623)), and
`nightly/ts/fixtures/model/Cargo.toml` advances past that commit:

- Delete `nightly/ts/src/lower/flate.rs` and remove its hooks and references in
  `nightly/ts/src/lower/mod.rs`, `nightly/ts/src/lower/stock.rs`,
  `nightly/ts/src/lower/library.rs`, `nightly/ts/src/census.rs`,
  `nightly/ts/src/program.rs` (`FLATE_WASM`, module copy and `.wasm` cleanup),
  `nightly/ts/src/config.rs` (`env::FLATE`), and `nightly/ts/src/cli.rs`.
- Delete `nightly/ts/runtime/rs/flate.ts`, `nightly/ts/runtime/flate/load.ts`, and its
  re-exports in `nightly/ts/runtime/rs.ts`.
- Delete `nightly/ts/flate/` and remove the `flate` subcommand and lint entry from
  `xtask/src/ts.rs`, `xtask/src/project.rs`, `xtask/src/main.rs`, and `xtask/src/test.rs`.
- Delete `nightly/ts/fixtures/flate/`, remove `"flate"` from
  `nightly/ts/fixtures/Cargo.toml`, update the `flate2` comment in
  `nightly/ts/moq/model.toml`, and remove `flate`, `flate_unset`, `flate_module`,
  and the `rs/flate` ES2024 `tsconfig` branch from `nightly/ts/tests/fixtures.rs`.
- Remove the `interop` module (`test_interop`, `ts_flate`) from `sh/dispatch.sh` (and its
  tests in `sh/dispatch.test.py`), severing the remaining `ffi/` -> `ts` CI dependency.
- Update `nightly/ts/README.md` to remove the `flate2` well-known-crate bullet and
  `flate_unset` test description, and delete [ts-flate-build](/quest/m0/ts-flate-build.md)
  if still open.
- Verify `rust2-ts` now refuses stock `flate2::Compress`/`Decompress` at its Rust span
  (since `zlib-rs` is unsafe) while translating the new zlib crate/module cleanly.

## Waiting

- moq-dev/moq: switch `rs/moq-net/src/model/flate.rs` from `flate2` to the published zlib crate/module ([moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623)), then bump `nightly/ts/fixtures/model/Cargo.toml`'s `moq-net` pin past that commit.

## Required

- [Crate and differential harness](/quest/m4/zlib/crate.md) - replacement zlib crate/module and differential coverage
- [Publish zlib crate](/quest/m4/zlib/publish.md) - publishes the crate so `moq-net` can switch to it

## Related

- [Prepare flate's FFI module outside its timed test](/quest/m0/ts-flate-build.md) - obsoleted when `nightly/ts/flate` is deleted
- [Split JS/TS FFI backends](/quest/m1/ffi-split/js-bindings.md) - narrows the same `sh/dispatch.sh` `interop` module this quest deletes
- [PR #1764](https://github.com/kixel-ai/rust2/pull/1764) - parked npm-package approach superseded by this epic
