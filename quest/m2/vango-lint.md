# [M] Single-pass workspace linter (vango lint) replacing cargo-sort and cargo-shear

## Goal

Add a configless `vango lint` subcommand (with `--fix`) built on `vango`'s shared workspace graph reader that parses `Cargo.toml`, `Cargo.lock`, and workspace sources once in memory to check manifest sorting, unused dependencies, and structural workspace boundaries in a single pass, replacing `rust2`'s `cargo-sort` and `cargo-shear` runs across all workspaces and cutting manifest/graph lint CPU for `rust2` and `moq-dev/moq`.

Non-goals: replacing upstream `cargo-deny` (crate bans, advisories, licenses) or `cargo-hakari` (workspace-hack generation and diffing), introducing a new config file or per-repo ban DSL, or duplicating `rust2-lite`'s `rustc`-level compile-CPU boundary lints ([nightly/driver/lite/README.md](/nightly/driver/lite/README.md)).

## Plan

Moved from [kixel-ai/quest#1785](https://github.com/kixel-ai/quest/issues/1785), where `moq-dev/moq`'s `just rs lint` spawns 7+ separate manifest/graph tools and 4 `cargo metadata` calls (10 to 25 CPU-s per run), and `rust2` currently runs `cargo-shear` and `cargo-sort` separately across 10 workspace/crate targets (`Cargo.toml`, `ffi/runtime/std`, `ffi/fixtures`, `kla`, `release`, `nightly/ts/fixtures`, `nightly/ts/fixtures/{model,bindgen,encoder}`, and `vango`).

Decided 2026-12-11 (maintainer triage of [#1579](https://github.com/kixel-ai/rust2/issues/1579)):
- ✅ Scope `vango lint` in `m2` on top of [graph-and-cache](/quest/m1/vango/graph-and-cache.md)'s workspace graph reader, covering manifest sorting, unused dependencies, and configless workspace boundary checks in a single pass, and replacing `rust2`'s `cargo-sort` and `cargo-shear` runs (rejected: closing [#1579](https://github.com/kixel-ai/rust2/issues/1579) without a quest, or implementing Rust manifest linting in `kixel-ai/quest`).
- ✅ Keep `cargo-deny` and `cargo-hakari` upstream and out of scope, and keep `vango lint` configless (rejected: reimplementing `cargo-deny` bans or `cargo-hakari` unification inside `vango`, or adding a linter config file).

Implementation:
- **Shared single-pass graph load**: build `vango lint` directly on [graph-and-cache](/quest/m1/vango/graph-and-cache.md)'s native `Cargo.toml` + `Cargo.lock` workspace reader so all checks share one parsed workspace model with zero `cargo metadata` subprocesses. Report every failure with `<file>:<line>:<column>` diagnostics and a non-zero exit status; fail loud on malformed manifests.
- **Manifest sorting**: enforce canonical key, table, and dependency ordering matching `cargo sort --workspace --no-format` (check mode by default; `--fix` rewrites manifests via `toml_edit` preserving comments and formatting so it never fights `taplo`).
- **Unused dependencies (preserving `#[path]` mounts and transitive version pins)**:
  - Scan workspace members' `src/`, `tests/`, `benches/`, `examples/`, and `build.rs` statically across normal, dev, build, target-specific (`[target.'cfg(...)'.dependencies]`), renamed (`package = ...`), `[workspace.dependencies]` inherited, proc-macro/`macro_use`/`extern crate`, and optional `dep:`/`?` feature-gated dependencies.
  - Follow `#[path = "..."]` module mounts and respect nested workspace member boundaries so files mounted across subdirectories (such as `ffi/tests/miri/*.rs`, which currently needs `[workspace.metadata.cargo-shear] ignored-paths` in root `Cargo.toml`) produce zero false positives without configuration.
  - Detect deliberate transitive version/feature pins from `Cargo.lock`: when a direct dependency also appears transitively under another direct dependency in `Cargo.lock` and constrains its resolved version or feature set (such as `unicase = "=2.8.1"` pinning `pulldown-cmark`'s Unicode folding in `ffi/ir/Cargo.toml`), preserve it in check mode and `--fix`, and require `--fix` to verify against `Cargo.lock` that removing a dependency does not alter transitive resolution constraints before editing a manifest.
  - Honor existing inline `[package.metadata.cargo-shear]` / `[workspace.metadata.cargo-shear]` ignore lists on stock crates (so shadow parity on `rust2` and `moq` needs no new config file, while `rust2` can drop its two `cargo-shear` metadata blocks once `#[path]` and transitive-pin detection are verified).
  - Before retiring `cargo-shear`, compare coverage against the pinned Cargo's built-in unused-dependency lint (which only checks targets and features actually compiled) on `rust2` and `moq` to confirm static scanning catches unbuilt targets and optional features without false positives.
- **Configless workspace boundary checks**: enforce valid Cargo workspace invariants derivable solely from `Cargo.toml` and `Cargo.lock` in the same pass, without rejecting valid Cargo path dependencies:
  - reject broken or missing local `path` targets and path-dependency package-name mismatches,
  - allow valid versionless path dependencies (such as `vangod` -> `vango-cache`, installed from source) and valid cross-workspace path dependencies (such as `nightly/` into the root stable workspace per [repo-restructure](/quest/m1/repo-restructure/README.md)), while flagging `publish = false` crates depended on by a crate that explicitly sets `publish = true` or a non-empty `publish = [...]` registry list,
  - flag sibling members of the same workspace referenced by version-only without `path`, and
  - flag unused or conflicting `[workspace.dependencies]` entries.
- **Shadow parity and `rust2` cutover**: run `vango lint` in shadow parity against `cargo-shear` and `cargo-sort` across every `rust2` workspace and `moq-dev/moq` (plus deliberate-failure tests covering normal, dev, build, target-specific, aliased, `#[path]`-mounted, transitive-pin, and optional-feature dependencies) until diagnostics and exit verdicts match. Replace `rust2`'s `cargo-sort` and `cargo-shear` calls in `xtask`'s lint/fix flow (see [xtask](/quest/m1/repo-restructure/xtask.md); or `justfile` / `sh/dispatch.sh` and module justfiles if `xtask` has not landed yet), remove `cargo-shear` and `cargo-sort` from `flake.nix`, `mise.windows.toml`, and `sh/check-mise.py`, and record same-host before/after CPU time and wall time across `rust2` and `moq`.

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the native Cargo.toml and Cargo.lock workspace graph reader

## Related

- [Replace sub-justfiles and non-dispatch sh/* scripts with stable Rust xtask](/quest/m1/repo-restructure/xtask.md) - consolidates rust2's lint and fix flows where vango lint replaces cargo-sort and cargo-shear

## Closes

- [#1579](https://github.com/kixel-ai/rust2/issues/1579)
