# [S] Automated patch release and gated breaking Release PR workflow

## Goal

Implement `rust2-release run` and a reusable GitHub Actions workflow template implementing the settled `stable` release flow: auto-publishing patch-only changes directly on `stable` with zero Release PRs, and opening one gated Release PR on `stable` only when a minor or major bump is required.

Non-goals: modifying `kixel-ai/quest` or `moq-dev/moq` workflows directly (tracked in [kixel-ai/quest#1296](https://github.com/kixel-ai/quest/issues/1296) and [moq-dev/moq#10400](https://github.com/moq-dev/moq/issues/10400)), or running LLMs inside `rust2-release`.

## Plan

Completes [rust2-release](/quest/m1/release/README.md) by combining planning, semver analysis, bumping, and publishing into the `stable` branch entry point decided on 2026-12-02:

- **Three-path `rust2-release run` on `stable`:**
  1. **Resume / publish an approved committed batch:** inspect whether any crate's committed version on `HEAD` is missing from crates.io, missing its `<crate>-v<version>` remote tag, or missing its GitHub Release (so a rerun after registry upload succeeded always finishes remaining tags and GitHub Releases before planning any new batch).
     - Compare each pending committed version against its latest published crates.io version (never relying on whether `Cargo.toml` needed further edits).
     - If the pending committed batch includes any breaking jump (minor on `0.x`, major on `>=1.0`, or `0.0.x` incompatible jump, such as a manually pre-bumped `0.22.0` promotion commit), publish or resume ONLY after verifying that `HEAD` came from a merged gated Release PR (or explicit release-gate approval verification recorded on that commit); if not yet approved, fall through to path (3) to open the gated Release PR instead of bypassing approval!
     - Run the configured `pre-release` gate (e.g. `quest check --release` against fresh `origin/main`) before publishing, then run `publish` (topological OIDC upload, sparse-index wait, then per-crate tag push and GitHub Release).
  2. **Patch-only changes (`requires_gate == false`, all bumps compatible against crates.io):**
     - Run the configured `pre-release` gate (`quest check --release` against fresh `origin/main`) before pushing so an `m0` blocker filed on `main` after promotion still holds direct patch pushes.
     - Run `bump` (manifest + `Cargo.lock` + `post-bump` hook + `cargo publish --dry-run`).
     - Commit the bump as the release bot and push ONLY the bump commit (no tags yet) directly to `stable` using the release GitHub App token (configured as a ruleset bypass actor on `stable`), failing cleanly if `stable` moved concurrently (letting the next serialized workflow run handle the new head).
     - Re-run the `pre-release` gate against fresh `origin/main`, then run `publish` (each `<crate>-v<version>` tag is pushed only after that crate version is visible on crates.io, followed by its GitHub Release). Zero Release PRs are created.
  3. **Breaking changes (`requires_gate == true`, any minor/major/incompatible bump over published crates.io versions, including manually pre-bumped unpublished versions):**
     - Run `bump` (or preserve already-pre-bumped manifest versions when no further bump is needed) on a deterministic bot branch (e.g. `rust2-release/<base>`), commit any bumped manifests + `Cargo.lock` + `post-bump` hook output, and write `plan --json` as an output/artifact.
     - Open or update one gated Release PR targeting `stable` (never force-closing a maintainer's or LLM step's `MIGRATE.md` commit on top when the base plan hasn't invalidated it, and listing exact version changes, `cargo-semver-checks` diagnostics, and external `api-diff` summaries in the PR body).
     - Stop without publishing; merging the reviewed Release PR lands the approved commit on `stable`, and the next run verifies approval in path (1) and publishes.
- **Dry-run and CI documentation:**
  - Support `--dry-run` on `rust2-release run` so repositories can validate the full pipeline without pushing, opening PRs, or publishing.
  - Document the CLI, `[workspace.metadata.release]` schema (`groups`, `post-bump`, `pre-release`, `check`), external checker exit-0 JSON contract, `plan --json` schema for Quest's LLM `MIGRATE.md` step, and a minimal reusable `stable` workflow example in `release/README.md` (and link `release/README.md` from root [README.md](/README.md)).

Tests: end-to-end integration tests against a local bare git remote plus mock GitHub and crates.io servers verifying (1) patch-only commit runs `pre-release` gate, auto-bumps, runs `post-bump`, pushes only the commit directly to `stable`, re-checks `pre-release`, publishes via OIDC, and pushes tags only after crates.io visibility with zero PRs, (2) an `m0` blocker failing `pre-release` blocks both direct patch push and publishing, (3) a manually pre-bumped breaking commit on `stable` without Release PR approval opens a gated Release PR instead of publishing directly, (4) merging that Release PR verifies approval and completes OIDC publish + tags + GitHub Releases without proposing a follow-up PR, (5) a rerun after crates.io upload succeeded finishes missing tags and GitHub Releases before planning a new batch, (6) concurrent advance on `stable` fails cleanly without force-pushing, and (7) `rust2-release run --dry-run` succeeds cleanly against `moq-dev/moq` with measured wall-time recorded in the PR.

## Required

- [Shared-build cargo-semver-checks and external API-diff hook](/quest/m1/release/semver.md) - detects breaking changes and populates structured break diagnostics
- [Manifest bumping, post-bump hooks, and resumable OIDC publishing](/quest/m1/release/bump-and-publish.md) - applies bumps, runs post-bump hooks, and publishes via OIDC
