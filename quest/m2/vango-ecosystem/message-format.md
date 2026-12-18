# [M] Emit Cargo-compatible Vango diagnostics and artifact messages

## Goal

Support Cargo's `--message-format` for Vango build, check, test, bench, and run commands (including Clippy diagnostics through `check` and `test` once [opt-out-defaults](/quest/m2/vango-ecosystem/opt-out-defaults.md) folds `vango clippy` into them), including cached actions.

## Plan

Keep this separate from target selection. Cargo's JSON protocol reports artifacts per target, while Vango can link several test targets into one executable. Preserve the target identity and launch information for each artifact independently of rendering or replaying compiler diagnostics. Differential-test JSON streams against Cargo, including failed builds and warm cache hits.

The original CLI decisions below define the existing commands to cover. Only message formatting remains.

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ add essential Cargo CLI selectors and lockfile-less `cargo fetch` handoff to `vango` so external library repos (`tokio`, `quinn`, `hyper`, `serde`) work smoothly without a permanent Cargo subprocess on hot builds (rejected: requiring manual `cargo fetch --locked` and committed lockfiles forever; adding `cargo --unit-graph` fallback).

- **Target selection & filtering (`vango/src/main.rs`, `unit.rs`):**
  - Support `--lib`, `--bin [NAME]`, `--bins`, `--test [NAME]`, `--tests`, `--example [NAME]`, `--examples`, `--bench [NAME]`, `--benches`, `--all-targets`, `--doc`, `--exclude <SPEC>`, `--target-dir`, `--locked`, `--frozen`, `--offline`, `--message-format`, and `--keep-going`.
  - Allow `-F <member>/<feat>` for any workspace member, not only selected roots (`feature.rs:101-106`), and stop `vango test` from compiling all examples when `--lib` or `--test` is requested (`unit.rs:179-180`).
- **Core subcommands:** add `vango run` (honoring `package.default-run`), `vango bench`, and `vango clippy` (and `--clippy` on `vango check`).
- **Seamless fetch & daemon UX:**
  - When `Cargo.lock` is missing or a locked registry/git package is not yet unpacked under `CARGO_HOME` (and `--offline`/`--frozen` is not set), run `cargo fetch` once (or `cargo generate-lockfile` + `cargo fetch` when unlocked) and proceed directly with `vango`'s native graph load.
  - Keep zero Cargo subprocesses on every subsequent build once packages are unpacked.
