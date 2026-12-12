# [M] Config-optional rust2-ts CLI, --version, and optional tsc without [bind]

## Goal

A user can run `rust2-ts --out <dir>` on a pure-Rust crate with no `ts.toml` and no global `tsc` installed, pass `--flag=value` and `--version` / `-V` to shared driver CLIs, and still get strict `tsc` type-checking whenever `[bind]` is used or `--check` is requested.

Non-goals: removing `[bind]` or `--cfg rust2_ts` (owned by [ts-configless](/quest/m3/ts-configless.md) in `m3`), or embedding `tsrs` in-process (owned by [ts-tsrs](/quest/m3/ts-tsrs.md)).

## Plan

Implements the zero-friction CLI ergonomics for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Shared CLI improvements in `nightly/driver/src/cargo.rs` (and `ffi/src/cli.rs`):**
  - Add `--version` and `-V` using a shared `<tool> <version> (<pinned-nightly>)` format across tools. For `rust2-ts` (and any future tool split behind a thin launcher), handle `--version` / `-V` in the thin launcher so it prints without requiring `librustc_driver` to load; unsplit drivers (`rust2-ffi`) keep the same flag and format once loaded.
  - Support `--flag=value` syntax alongside `--flag value` for every value-taking option (`--out=...`, `--config=...`, `--census=...`, `--manifest-path=...`, and `rust2-ffi`'s `--target=...`, `--with=...`, `--api=...`, `--baseline=...`).
- **Make `--config ts.toml` optional in `rust2-ts`:**
  - When `--config` is omitted, derive `package` from `--manifest-path` (or `./Cargo.toml`, matching `rust2-ffi`'s facade discovery), discover effectively public exports from the crate root (including `pub use` re-exports from dependencies, following the exported-path walk pattern of the deleted pure-Go translator's [`go/src/lower/names.rs`](https://github.com/kixel-ai/rust2/blob/35d85acceafe9eb6017b2aef8ffa418a9f09798a/go/src/lower/names.rs) rather than reusing `--census`'s empty-root scan, which visits unreachable private items and misses re-exports), traverse private items only when reached from those exported roots, and include `Display` and `Debug` impls on exported `pub` types. Keep `--census`'s broad scan unchanged for census reports.
  - Keep `--config <ts.toml>` working unchanged for crates that select explicit `roots` or declare `[bind]` entries, and allow `--package <name>` if `--manifest-path` points to a virtual workspace or multi-package manifest (failing loudly when ambiguous).
- **Make `tsc >= 7.0` optional when `[bind]` is empty:**
  - Always run `tsc` when `[bind]` is non-empty (validating user bindings per AGENTS.md), when `--check` is explicitly passed, and in `just ts test` / CI so translator self-checks never weaken.
  - When `[bind]` is empty and `--check` is not passed, skip invoking `tsc` so pure-Rust users do not need TypeScript 7 installed globally just to generate `.ts` files. Update `nightly/ts/README.md` to document clearly that `tsc` self-checking runs automatically when `[bind]` is present or `--check` is passed (rather than promising unconditional `tsc` checking without `--check`).
  - When `tsc` is required, look for `./node_modules/.bin/tsc` (walking up from the package/output directory) before falling back to `PATH`, and if missing or below 7.0, fail loudly with an exact actionable install command (`npm install -g typescript@7` or local project install).
- **Docs:** update `nightly/ts/README.md` to lead with `crabx rust2-ts --out dir` / `rust2-ts setup` and document `--config` and `--check` as optional.

Tests: CLI unit tests for `--version`/`-V`, `--flag=value`, optional `--config`, and `tsc` discovery/gating; fixture integration tests translating a pure-Rust fixture with no `ts.toml` and no `tsc` on `PATH`, plus confirming `--check` and `[bind]` still fail loudly at the Rust span when `tsc` rejects output or is missing.

## Required

- [Shared driver launcher, setup subcommand, and user-cached MIR sysroot](/quest/m2/driver-launcher-sysroot.md) - provides the launcher entry point and embedded pinned-nightly metadata that `--version` prints

## Related

- [rust2-ts with no ts.toml](/quest/m3/ts-configless.md) - finishes removing `ts.toml`, `[bind]`, and `--cfg rust2_ts` once remaining `--config` callers migrate
- [type-check in process with tsrs](/quest/m3/ts-tsrs.md) - removes external `tsc` even for `[bind]` and `--check` once `tsrs` stabilizes
