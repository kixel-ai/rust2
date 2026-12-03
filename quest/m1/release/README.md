# rust2-release: fast workspace releaser replacing release-plz

## Goal

Build `rust2-release` under `release/` (exported as `packages.release` in `flake.nix`), a fast, configless Rust workspace release tool that replaces `release-plz` for `moq` and the rest of the fleet (`rind`, `rust2`, `crabx`, `kodecs`, `mp4-atom`), using shared-build `cargo-semver-checks`, shared-minor/independent-patch version groups, and native crates.io OIDC publishing, designed to plug directly into `kixel-ai/quest`'s `stable` release flow without churning release PRs or `CHANGELOG.md` files.

Non-goals: duplicating `rust2-ffi --baseline` signature checks (tracked in [ffi-baseline-signatures](/quest/m1/ffi-baseline-signatures.md)), replacing non-Rust package publishers (npm, PyPI, Maven, Swift, Go, Dart stay in their own workflows), absorbing `moq`'s `sh/version.py` multi-ecosystem bumping into v1, or preserving backwards compatibility with `.release-plz.toml` and per-crate `CHANGELOG.md` files.

## Plan

`release-plz` in `moq-dev/moq` takes ~45 to 60 minutes per hosted run (rebuilding rustdoc crate-by-crate in temporary directories), splits `version_group` members across its two-pass planner and causes infinite no-op ping-pong bumps ([moq-dev/moq#10377](https://github.com/moq-dev/moq/pull/10377)), creates empty follow-up PRs from `dependencies_update = true` mutating `Cargo.lock` on binary crates (e.g. `moq-dev/moq` commit `234dec3337`), cascades doc-only edits into downstream patch releases (e.g. commit `bb35bde15e`), treats breaking dependency updates as patches even when types are re-exported, forces a second Release PR on `stable`, and needs `sh/version.py` and `nix/Cargo.nix` workarounds around it.

Decided 2026-12-02 (maintainer, `/quest-plan` in `rust2`):

- ✅ Build `rust2-release` in `kixel-ai/rust2` under `release/` with binary name `rust2-release` (rejected: building in `kixel-ai/quest` in TypeScript; keeping stock `release-plz`; picking a standalone codename from day one; dropping the work).
- ✅ Put the epic in `m1` now and file cross-repo follow-up issues in `kixel-ai/quest` ([kixel-ai/quest#1296](https://github.com/kixel-ai/quest/issues/1296)) and `moq-dev/moq` ([moq-dev/moq#10400](https://github.com/moq-dev/moq/issues/10400)) so `quest`'s `rind` spike validates `main`/`stable` promotion and back-sync first, then swaps stock `release-plz` for `rust2-release` once this epic lands (rejected: blocking `quest`'s `rind` spike on this tool; deferring to `m3`).
- ✅ Release gating on `stable`: auto-publish patch-only changes directly on `stable` with zero Release PRs, and open one gated Release PR on `stable` only when a minor/major bump is needed (rejected: gating minor/major on the `main -> stable` Promotion PR itself with zero Release PRs ever; keeping a Release PR for every release).
- ✅ Direct patch push on protected `stable`: the release GitHub App runs the repo's `post-bump` hook and `cargo publish --dry-run`, then pushes the patch-bump commit and tags directly to `stable` as an exempted ruleset bypass actor before OIDC publishing (rejected: auto-enqueuing a transient bump-only PR through `stable`'s fast-path merge queue).
- ✅ Changelogs and breaking docs: delete per-crate `CHANGELOG.md` files; use GitHub Releases for release notes and LLM-generated `MIGRATE.md` only on breaking minor/major cuts (rejected: GitHub Releases only with no `MIGRATE.md`; keeping per-crate `CHANGELOG.md`).
- ✅ Deterministic CLI boundary: `rust2-release` stays 100% deterministic and credential-free with respect to model providers, emitting structured JSON (`plan --json`) of `cargo-semver-checks` diagnostics, external `api-diff` findings, and PR `Impact` sections that `kixel-ai/quest` or a workflow LLM step turns into `MIGRATE.md` on breaking Release PRs (rejected: calling LLMs directly from `rust2-release`).
- ✅ Rust-first scope and config: configless by default for normal Cargo workspaces, with optional `[workspace.metadata.release]` in `Cargo.toml` only for shared-minor groups, `post-bump` hooks (such as `just rs cargo-nix`), and pluggable external semver checkers (such as `just api-diff` or `rust2-ffi --baseline`) (rejected: absorbing `sh/version.py` multi-ecosystem bumping via `version.json` in v1; storing release config in `quest.toml`).
- ✅ Change detection and cascade rule: bump only on packaged source changes (skipping doc/test/bench-only edits and external `Cargo.lock` churn); never cascade patch bumps to library crates, DO cascade patch bumps to `bin`/`cdylib`/`staticlib` artifact crates when a workspace dependency's code changed, and re-check semver on breaking dependency bumps to catch re-export breaks (rejected: no cascade even to artifact crates; cascading patch bumps to all workspace dependents).

## Related

- [Catch binding signature breaks and exhaustive enum additions in the FFI baseline](/quest/m1/ffi-baseline-signatures.md) - covers per-language `rust2-ffi` breaking-change detection that plugs in via the external checker hook
- [Publish kla to crates.io](/quest/m1/kla-publish.md) - exercises crates.io Trusted Publishing in this repo
