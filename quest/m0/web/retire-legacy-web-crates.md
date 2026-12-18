# [S] Delete web/kodecs (rust2-web) and web/zlib (rust2-zlib)

## Goal

Remove `web/kodecs/` (`rust2-web`, `rust2-web-harness`) and `web/zlib/` (`rust2-zlib`, `rust2-zlib-core`) along with all workspace, `xtask`, `nightly/ts` fixture, dispatch, and release references, leaving `rust2/web/` clean for the `rust2-wasm` (`wasm32-wasip1`) browser host crates and closing [#1947](https://github.com/kixel-ai/rust2/issues/1947).

Non-goals: building the replacement browser-only `web/codecs` crate (owned by [web-media/codecs.md](/quest/m1/web-media/codecs.md)), changing `moq-dev/moq` (which already runs `zlib-rs` natively inside `wasm32-wasip1`), or deleting `rust2-ts` (`m4`).

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Delete `web/kodecs` (`rust2-web`):** a unified native+web codec interface is the wrong long-term abstraction because browser WebCodecs operates on opaque GPU handles (`VideoFrame`/`AudioData`) and has fundamentally narrower capabilities than native hardware pipelines (`moq-video`/`moq-audio`); `web/kodecs` had zero production consumers and existed only as an `m4` `rust2-ts` fixture (rejected: unifying `web-codecs` into `web/kodecs`; keeping `web/kodecs` graduating to `kodecs-web` for `rust2-ts`).
- ✅ **Delete `web/zlib` (`rust2-zlib`):** `web/zlib` existed only so `m4` `rust2-ts` could call `unsafe` `zlib-rs` through an embedded `wasm32-unknown-unknown` base64 blob; on `rust2-wasm` (`wasm32-wasip1`), `moq-net` compiles `zlib-rs` directly into `moq.wasm` natively, so `@moq/net` drops `pako` without any separate zlib crate (if a standalone browser zlib package is ever wanted later, `moq` can export `@moq/zlib` via `rust2-wasm`) (rejected: keeping `web/zlib` in `m4`; filing a `@moq/zlib` migration issue now).

Implementation:
- Delete `web/kodecs/` and `web/zlib/` directories completely, along with `nightly/ts/fixtures/web/` and `nightly/ts/fixtures/zlib/`.
- Remove `"web/kodecs"`, `"web/kodecs/harness"`, `"web/zlib"`, and `rust2-web` from root `Cargo.toml`, `nightly/ts/tests/Cargo.toml`, `Cargo.lock`, and `nightly/Cargo.lock`.
- Remove `rust2-web`, `rust2-web-harness`, `rust2-zlib`, `rust2-zlib-core`, and `web/zlib/wasm` wiring from `xtask/src/main.rs`, `xtask/src/cut.rs`, `xtask/tests/cut.rs`, `xtask/src/project.rs`, `nix/packages.nix`, `.gitattributes`, `sh/dispatch.sh`, `sh/dispatch.test.py`, `.github/workflows/nightly.yml` (`web`/`zlib` modules), `.github/workflows/queue-build.yml` (`web/zlib/release.sh`), `.github/workflows/release.yml` (zlib jobs), `justfile`, and `CONTRIBUTING.md` (keeping `rust2-std` cutover intact).
- Remove the `web/kodecs` and `web/zlib` fixture cases from `nightly/ts/tests/fixtures.rs` while keeping all other `rust2-ts` fixtures (including `fixtures/encoder`) green in `just ci`.
- Verify `nix develop --command quest gate just ci` passes with zero remaining references to `rust2-web`, `rust2-zlib`, `web/kodecs`, or `web/zlib` in active code, Nix, or workflows, and confirm downstream [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623) is closed once the deletion lands.

## Closes

- [#1947](https://github.com/kixel-ai/rust2/issues/1947)

## Related

- [Browser WebCodecs crate](/quest/m1/web-media/codecs.md) - browser-only WebCodecs replacement over `rust2-web-host`
- [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623) - downstream `rust2-zlib` migration issue superseded by this decision
