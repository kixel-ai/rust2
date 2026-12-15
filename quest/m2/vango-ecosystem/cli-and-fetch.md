# [M] Add Cargo CLI target selectors, subcommands, and lockfile-less fetch handoff

## Goal

Give `vango` the Cargo target selection flags, core subcommands, and seamless lockfile-less fetch workflow required to develop and test large external workspaces (`tokio`, `quinn`, `hyper`, `bevy`) without compiling every example or integration test unconditionally or manually pre-running `cargo fetch --locked`.

Non-goals: reimplementing crates.io version resolution inside `vango-graph` (use `cargo generate-lockfile` / `cargo fetch` handoff only when `Cargo.lock` or unpacked crates are missing), or adding `cargo publish` / `cargo add`.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ add essential Cargo CLI selectors and lockfile-less `cargo fetch` handoff to `vango` so external library repos (`tokio`, `quinn`, `hyper`, `serde`) work smoothly without a permanent Cargo subprocess on hot builds (rejected: requiring manual `cargo fetch --locked` and committed lockfiles forever; adding `cargo --unit-graph` fallback).

- **Target selection & filtering (`vango/src/main.rs`, `unit.rs`):**
  - Support `--lib`, `--bin [NAME]`, `--bins`, `--test [NAME]`, `--tests`, `--example [NAME]`, `--examples`, `--bench [NAME]`, `--benches`, `--all-targets`, `--doc`, `--exclude <SPEC>`, `--target-dir`, `--locked`, `--frozen`, `--offline`, `--message-format`, and `--keep-going`.
  - Allow `-F <member>/<feat>` for any workspace member, not only selected roots (`feature.rs:101-106`), and stop `vango test` from compiling all examples when `--lib` or `--test` is requested (`unit.rs:179-180`).
- **Core subcommands:** add `vango run` (honoring `package.default-run`), `vango bench`, and `vango clippy` (and `--clippy` on `vango check`).
- **Seamless fetch & daemon UX:**
  - When `Cargo.lock` is missing or a locked registry/git package is not yet unpacked under `CARGO_HOME` (and `--offline`/`--frozen` is not set), run `cargo fetch` once (or `cargo generate-lockfile` + `cargo fetch` when unlocked) and proceed directly with `vango`'s native graph load.
  - Keep zero Cargo subprocesses on every subsequent build once packages are unpacked.
- **Verify:** differential-test target selection (`--lib`, `--test`, `--bin`, `--example`, `--exclude`, `run`, `clippy`) against `cargo --unit-graph` and test a lockfile-less workspace end-to-end.

## Required

- [Fix verified Cargo manifest, feature, lint, and config bugs in vango-graph and vango](/quest/m2/vango-ecosystem/cargo-graph-fixes.md) - ensures target selection and CLI commands run on a sound manifest/feature model
