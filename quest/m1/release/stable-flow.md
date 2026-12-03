# [S] Automated patch release and gated breaking Release PR workflow

## Goal

Implement `rust2-release run` and a reusable GitHub Actions workflow template implementing the settled `stable` release flow: auto-publishing patch-only changes directly on `stable` with zero Release PRs, and opening one gated Release PR on `stable` only when a minor or major bump is required.

Non-goals: modifying `kixel-ai/quest` or `moq-dev/moq` workflows directly (tracked in [kixel-ai/quest#1296](https://github.com/kixel-ai/quest/issues/1296) and [moq-dev/moq#10400](https://github.com/moq-dev/moq/issues/10400)), or running LLMs inside `rust2-release`.

## Plan

Completes [rust2-release](/quest/m1/release/README.md) by combining planning, semver analysis, bumping, and publishing into the `stable` branch entry point decided on 2026-12-02:

- **Three-path `rust2-release run` on `stable`:**
  Every release commit authored by `rust2-release` (both direct patch commits and gated breaking Release PR commits) carries a machine-readable `Rust2-Release-Batch` commit trailer recording the planned `(crate, version)` pairs and `gated: true|false`.
  1. **Resume / publish an already-planned committed batch at its original commit:**
     - Walk `stable`'s commit history (oldest unfinished first) for commits carrying a `Rust2-Release-Batch` record where any recorded `(crate, version)` is still missing from crates.io, missing its remote `<crate>-v<version>` tag on that commit, or missing its GitHub Release.
     - Limit this resume/publish path strictly to commits that carry a `Rust2-Release-Batch` record (proving they already passed `plan` and full semver analysis). Never treat an unplanned commit on `stable` with manually edited unpublished versions as an approved batch.
     - For any unfinished batch whose record marks `gated: true` (or whose recorded version is a breaking jump over crates.io), verify that the commit landed via a merged gated Release PR (or explicit release-gate approval verification) before proceeding.
     - Run the configured `pre-release` gate (e.g. `quest check --release` against fresh `origin/main`), then run `publish` **at that recorded release commit SHA** (checked out in a detached worktree if `stable` has since advanced, so crates.io uploads and `<crate>-v<version>` tags always come from the original release commit, never from a newer `HEAD`). Only after every unfinished batch is fully finalized does `run` proceed to plan from `HEAD`.
  2. **Plan from `HEAD`, then auto-publish patch-only changes (`requires_gate == false`):**
     - Always run full `plan` (change detection + `cargo-semver-checks` + feature metadata + public-dep identity + external checker) on `HEAD` against published crates.io versions, including for any unplanned manual pre-bump (so a promotion that sets `1.2.3 -> 1.2.4` while removing a public API item is caught by semver analysis, promoted to breaking `1.3.0`, and routed to path (3) instead of publishing a breaking patch).
     - When `requires_gate == false` and at least one crate needs a patch bump:
       - Run the configured `pre-release` gate (`quest check --release` against fresh `origin/main`) before pushing so an `m0` blocker filed on `main` after promotion still holds direct patch pushes.
       - Run `bump` (manifest + `Cargo.lock` + `post-bump` hook + `cargo publish --dry-run`).
       - Commit the bump as the release bot with the `Rust2-Release-Batch` trailer (`gated: false`) and push ONLY the bump commit (no tags yet) directly to `stable` using the release GitHub App token (configured as a ruleset bypass actor on `stable`), failing cleanly if `stable` moved concurrently (letting the next serialized workflow run handle the new head).
       - Re-run the `pre-release` gate against fresh `origin/main`, then run `publish` at that commit (each `<crate>-v<version>` tag is pushed only after that crate version is visible on crates.io, followed by its GitHub Release). Zero Release PRs are created.
  3. **Breaking changes (`requires_gate == true`, any minor/major/incompatible bump over published crates.io versions, including manually pre-bumped unpublished versions):**
     - Run `bump` (or preserve already-pre-bumped manifest versions when they already satisfy the breaking target) on a deterministic bot branch (e.g. `rust2-release/<base>`), and write `plan --json` as an output/artifact.
     - Always ensure the bot branch has a non-empty tree diff against `stable` so GitHub accepts the Release PR: when manifests, `Cargo.lock`, and `post-bump` outputs already match `stable` (such as a pre-bumped promotion), commit a `MIGRATE.md` transition stub (or committed release-plan file) alongside the `Rust2-Release-Batch` trailer (`gated: true`) so the PR carries a concrete change for migration review.
     - Open or update one gated Release PR targeting `stable` (never force-closing a maintainer's or LLM step's `MIGRATE.md` commit on top when the base plan hasn't invalidated it, and listing exact version changes, `cargo-semver-checks` diagnostics, and external `api-diff` summaries in the PR body).
     - Stop without publishing; merging the reviewed Release PR lands the `Rust2-Release-Batch` commit on `stable`, and the next run verifies approval in path (1) and publishes at that exact commit.
- **Dry-run and CI documentation:**
  - Support `--dry-run` on `rust2-release run` so repositories can validate the full pipeline without pushing, opening PRs, or publishing.
  - Document the CLI, `[workspace.metadata.release]` schema (`groups`, `post-bump`, `pre-release`, `check`), `Rust2-Release-Batch` trailer format, external checker exit-0 JSON contract, `plan --json` schema for Quest's LLM `MIGRATE.md` step, and a minimal reusable `stable` workflow example in `release/README.md` (and link `release/README.md` from root [README.md](/README.md)).

Tests: end-to-end integration tests against a local bare git remote plus mock GitHub and crates.io servers verifying (1) patch-only commit runs `pre-release` gate, auto-bumps, runs `post-bump`, pushes only the commit (with `Rust2-Release-Batch` trailer) directly to `stable`, re-checks `pre-release`, publishes via OIDC, and pushes tags only after crates.io visibility with zero PRs, (2) an `m0` blocker failing `pre-release` blocks both direct patch push and publishing, (3) an unplanned manual patch pre-bump (`1.2.3 -> 1.2.4`) that removes a public API item is caught by full semver analysis and opens a breaking Release PR instead of publishing a breaking patch, (4) a pre-bumped breaking promotion whose manifests and generated files already match `stable` still commits a migration/plan stub on the bot branch and opens a non-empty gated Release PR rather than failing or publishing directly, (5) merging that Release PR verifies approval and completes OIDC publish + tags + GitHub Releases without proposing a follow-up PR, (6) a rerun after crates.io upload succeeded and a later promotion advanced `stable` finalizes the missing tag and GitHub Release from the original recorded release commit SHA (never tagging the newer `HEAD`) before planning from `HEAD`, (7) concurrent advance on `stable` fails cleanly without force-pushing, and (8) `rust2-release run --dry-run` succeeds cleanly against `moq-dev/moq` with measured wall-time recorded in the PR.

## Required

- [Shared-build cargo-semver-checks and external API-diff hook](/quest/m1/release/semver.md) - detects breaking changes and populates structured break diagnostics
- [Manifest bumping, post-bump hooks, and resumable OIDC publishing](/quest/m1/release/bump-and-publish.md) - applies bumps, runs post-bump hooks, and publishes via OIDC
