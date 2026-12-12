# [L] rust2-ts with no ts.toml for safe-Rust crates

## Goal

[rust2-ts](/nightly/ts/README.md) translates any pure safe-Rust crate's whole `pub` API with no `ts.toml`: the package is the crate it runs on, every `pub` item is a root, a `pub` type's `Display` and `Debug` come along with it, `[bind]` is retired, and `--cfg rust2_ts` is removed from `nightly/driver/launch/src/profile.toml`.

Non-goals: translating `unsafe`/compute crates like whole `moq-net` (including `zlib-rs` and Tokio's runtime), which stay on `rust2-wasm` per [ts-simplify](/quest/m1/ts-simplify/README.md).

## Plan

Decided 2026-11-04, 2026-12-03, 2026-12-07, and 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Every tool is configless with opinionated names and defaults. Making `--config` optional for pure-Rust crates moved to [cli-ergonomics](/quest/m2/ts-release/cli-ergonomics.md); removing `ts.toml` completely, retiring `[bind]`, and dropping `--cfg rust2_ts` stay here in `m3`.
- ✅ Re-scoped on 2026-12-10 to safe-Rust crates (dropping the old `Required` links on `m3/ts-model/translate.md` and `m2/wasm/README.md`, since `ts-simplify` keeps `unsafe`/compute crates like whole `moq-net` in `rust2-wasm` and the old WASM kill-switch is retired).

Implementation:
- Retire remaining `[bind]` config entries across fixtures (`nightly/ts/fixtures/crates/dep`, `nightly/ts/fixtures/encoder`, and any remaining safe-Rust fixtures) by converting fixtures that name a few roots into crates whose `pub` API is those roots and using the standard runtime for common crates and [dedicated web types](/quest/m3/ts-web-types.md) for generic JS equivalents through `wasm-bindgen` imports ([ts-wasm-bindgen](/quest/m2/ts-wasm-bindgen.md)).
- Migrate or retire every remaining `--config` caller before removing `ts.toml` parsing: `nightly/ts/justfile`'s MoQ canary translation and scheduled census (`nightly/ts/moq/*.toml`), `bench/generation/run.py`, and the model fixture. When retiring `nightly/ts/moq/model.toml` and its census-only `[bind]` entries, preserve its roots in a configless facade. [Model translation](/quest/m3/ts-model/translate.md) owns the clock, tasks and zero-refusal check over the discovered re-exports.
- Remove `--cfg=rust2_ts` from `nightly/driver/launch/src/profile.toml` (use standard target cfgs for platform differences and [native-tested Cargo features](/quest/m3/ts-model/README.md) for unsafe hot paths).
- Delete `ts.toml` parsing from `rust2-ts` only after all callers above are migrated or retired, and update CLI/docs.

Public API: the command line, and what a translation exports.

## Related

- [Config-optional rust2-ts CLI](/quest/m2/ts-release/cli-ergonomics.md) - makes `--config` optional first
- [Browser APIs through wasm-bindgen](/quest/m2/ts-wasm-bindgen.md) - replaces hand-written browser `[bind]` entries
