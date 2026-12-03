# [S] Extend rust2-release for multi-workspace repos and migrate rust2's crates

## Goal

`rust2-release` supports `--manifest-path` (and multi-workspace repo configs) across `plan`, `bump`, `publish`, and `run`, and `kixel-ai/rust2` switches its publishable crates (`kla`, `rust2-std`, `rust2-release`, and the unified nightly workspace) onto `rust2-release`, retiring `.github/workflows/kla.yml` and `.github/workflows/std.yml`.

Non-goals: adding `rustc_private` to `rust2-release` (it stays pure stable Rust), or publishing `rust2-ts`/`rust2-driver` `0.1.0` yet (owned by [publish](/quest/m2/ts-release/publish.md)).

## Plan

Implements the `rust2-release` alignment for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03), sequenced after [m1/release](/quest/m1/release/README.md) so `moq` and `rind` cutover is not delayed:

- **Multi-workspace support in `rust2-release`:**
  - Accept `--manifest-path <Cargo.toml>` (repeatable or single) on `plan`, `bump`, `publish`, and `run`, plus an optional `[workspace.metadata.release]` / root config discovery path when a repository holds multiple Cargo workspaces with different toolchains (such as `rust2`'s stable workspaces `kla/`, `ffi/runtime/std/`, `release/` alongside the unified nightly workspace).
  - Keep `rust2-release` 100% pure stable Rust: each workspace runs `cargo metadata` / `cargo package` / `cargo doc` with that workspace's own `rust-toolchain.toml` (honoring `rustup` per workspace directory) while `rust2-release` itself builds and runs on stable.
  - Ensure `rust2-std`'s ABI invariant check (`ffi/release/std.py` verifying `abi.txt` has not changed within an ABI minor line) plugs cleanly into `[workspace.metadata.release].check` (exit-0 JSON adapter) so migrating off `.github/workflows/std.yml` keeps every safety check intact.
  - Verify `rust2-driver` source changes cascade a patch bump into `rust2-ts` (artifact crate) inside the unified nightly workspace, and conventional `!:` commits (including 6-week nightly bumps) lift `rust2-driver` and `rust2-ts` to `0.(MINOR+1).0`.
- **Migrate `rust2`'s bespoke publish workflows:**
  - Configure `rust2`'s release workflow using `rust2-release` and delete `.github/workflows/kla.yml` and `.github/workflows/std.yml` (updating crates.io Trusted Publisher registrations on `kla` and `rust2-std` if the workflow filename changes, or keeping a single canonical workflow filename).

Tests: fixture tests with two separate workspaces in one git repository (including one with an artifact crate depending on a workspace lib crate) verifying `plan`, `bump`, `publish`, and `run --dry-run` across both workspaces, plus running `rust2-release plan --dry-run` against `kixel-ai/rust2` itself.

## Required

- [rust2-release: fast workspace releaser replacing release-plz](/quest/m1/release/README.md) - provides the core `plan`, `semver`, `bump`, `publish`, and `run` implementation
- [Unify the nightly driver workspace and retire rust-toolchain symlinks](/quest/m2/ts-release/workspace-and-toolchains.md) - places `rust2-driver` and `rust2-ts` in one workspace so dependency cascades work natively
