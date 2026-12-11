# [M] Single-pass workspace linter (vango lint) replacing cargo-sort and cargo-shear

## Goal

Add a configless `vango lint` subcommand (with `--fix`) built on `vango`'s shared workspace graph reader that parses `Cargo.toml`, `Cargo.lock`, and workspace sources once in memory to check manifest sorting, unused dependencies, and structural workspace boundaries in a single pass, replacing `rust2`'s `cargo-sort` and `cargo-shear` runs across all workspaces and cutting manifest/graph lint CPU for `rust2` and `moq-dev/moq`.

Non-goals: replacing upstream `cargo-deny` (crate bans, advisories, licenses) or `cargo-hakari` (workspace-hack generation and diffing), introducing a new config file or per-repo ban DSL, or duplicating `rust2-lite`'s `rustc`-level compile-CPU boundary lints ([driver/lite/README.md](/driver/lite/README.md)).

## Plan

Moved from [kixel-ai/quest#1785](https://github.com/kixel-ai/quest/issues/1785), where `moq-dev/moq`'s `just rs lint` spawns 7+ separate manifest/graph tools and 4 `cargo metadata` calls (10 to 25 CPU-s per run), and `rust2` currently runs `cargo-shear` and `cargo-sort` separately across 8 workspace/crate targets (`Cargo.toml`, `ffi/runtime/std`, `ffi/fixtures`, `kla`, `release`, `ts/fixtures`, `ts/fixtures/{model,bindgen,encoder}`, and `vango`).

Decided 2026-12-11 (maintainer triage of [#1579](https://github.com/kixel-ai/rust2/issues/1579)):
- ✅ Scope `vango lint` in `m2` on top of [graph-and-cache](/quest/m1/vango/graph-and-cache.md)'s workspace graph reader, covering manifest sorting, unused dependencies, and configless workspace boundary checks in a single pass, and replacing `rust2`'s `cargo-sort` and `cargo-shear` runs (rejected: closing [#1579](https://github.com/kixel-ai/rust2/issues/1579) without a quest, or implementing Rust manifest linting in `kixel-ai/quest`).
- ✅ Keep `cargo-deny` and `cargo-hakari` upstream and out of scope, and keep `vango lint` configless (rejected: reimplementing `cargo-deny` bans or `cargo-hakari` unification inside `vango`, or adding a linter config file).

Implementation:
- **Shared single-pass graph load**: build `vango lint` directly on [graph-and-cache](/quest/m1/vango/graph-and-cache.md)'s native `Cargo.toml` + `Cargo.lock` workspace reader so all checks share one parsed workspace model with zero `cargo metadata` subprocesses. Report every failure with `<file>:<line>:<column>` diagnostics and a non-zero exit status; fail loud on malformed manifests.
- **Manifest sorting**: enforce canonical key, table, and dependency ordering matching `cargo sort --workspace --no-format` (check mode by default; `--fix` rewrites manifests via `toml_edit` preserving comments and formatting so it never fights `taplo`).
- **Unused dependencies**: scan workspace members' `src/`, `tests/`, `benches/`, `examples/`, and `build.rs` statically across normal, dev, build, target-specific (`[target.'cfg(...)'.dependencies]`), renamed (`package = ...`), `[workspace.dependencies]` inherited, proc-macro/`macro_use`/`extern crate`, and optional `dep:`/`?` feature-gated dependencies (with `--fix` removal). Before retiring `cargo-shear`, compare coverage against the pinned Cargo's built-in unused-dependency lint (which only checks targets and features actually compiled) on `rust2` and `moq` to confirm static scanning catches unbuilt targets and optional features without false positives.
- **Configless workspace boundary checks**: enforce structural workspace invariants derivable solely from `Cargo.toml` and `Cargo.lock` in the same pass:
  - publishable crates must not depend on `publish = false` crates or versionless path-only dependencies in normal or build dependency sections,
  - path dependencies must resolve inside the workspace root (catching accidental cross-workspace or host-relative path leaks),
  - sibling workspace member references must stay consistent with `[workspace.dependencies]` / local `path` declarations when defined at the workspace root, and
  - `Cargo.lock` stays in sync with declared workspace members and path dependencies.
- **Shadow parity and `rust2` cutover**: run `vango lint` in shadow parity against `cargo-shear` and `cargo-sort` across every `rust2` workspace and `moq-dev/moq` (plus deliberate-failure tests covering normal, dev, build, target-specific, aliased, and optional-feature dependencies) until diagnostics and exit verdicts match. Replace `rust2`'s `cargo-sort` and `cargo-shear` calls in `justfile`, `sh/dispatch.sh`, `ffi/justfile`, `kla/justfile`, `release/justfile`, `ts/justfile`, and `vango/justfile` with `vango lint` / `vango lint --fix`, and record same-host before/after CPU time and wall time.

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the native Cargo.toml and Cargo.lock workspace graph reader

## Closes

- [#1579](https://github.com/kixel-ai/rust2/issues/1579)
