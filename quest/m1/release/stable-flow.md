# [S] Automated patch release and gated breaking Release PR workflow

## Goal

Implement `rust2-release run` and a reusable GitHub Actions workflow template implementing the settled `stable` release flow: auto-publishing patch-only changes directly on `stable` with zero Release PRs, and opening one gated Release PR on `stable` only when a minor or major bump is required.

Non-goals: modifying `kixel-ai/quest` or `moq-dev/moq` workflows directly (tracked in [kixel-ai/quest#1296](https://github.com/kixel-ai/quest/issues/1296) and [moq-dev/moq#10400](https://github.com/moq-dev/moq/issues/10400)), or running LLMs inside `rust2-release`.

## Plan

Completes [rust2-release](/quest/m1/release/README.md) by combining planning, semver analysis, bumping, and publishing into the `stable` branch entry point decided on 2026-12-02:

- **Two-mode `rust2-release run` on `stable`:**
  1. **Already-bumped commit (e.g. a merged breaking Release PR):** if `Cargo.toml` versions on `HEAD` are unpublished on crates.io and `plan` needs no further bump, publish immediately (`publish`), tag, and create GitHub Releases.
  2. **Patch-only changes (`requires_gate == false`):**
     - Run `bump` (manifest + `Cargo.lock` + `post-bump` hook + `cargo publish --dry-run`).
     - Commit the bump as the release bot and push directly to `stable` using the release GitHub App token (configured as a ruleset bypass actor on `stable`), failing cleanly if `stable` moved concurrently (letting the next serialized workflow run handle the new head).
     - Immediately run `publish` (topological OIDC publish + tags + GitHub Releases). Zero Release PRs are created.
  3. **Breaking changes (`requires_gate == true`, any minor or major bump):**
     - Run `bump` on a deterministic bot branch (e.g. `rust2-release/<base>`), commit the bumped manifests + `Cargo.lock` + `post-bump` hook output, and write `plan --json` as an output/artifact.
     - Open or update one gated Release PR targeting `stable` (never force-closing a maintainer's or LLM step's `MIGRATE.md` commit on top when the base plan hasn't invalidated it, and listing exact version changes, `cargo-semver-checks` diagnostics, and external `api-diff` summaries in the PR body).
     - Stop without publishing; merging the reviewed PR lands the bumped versions on `stable`, and the next run hits path (1) to publish.
- **Dry-run and CI documentation:**
  - Support `--dry-run` on `rust2-release run` so repositories can validate the full pipeline without pushing, opening PRs, or publishing.
  - Document the CLI, `[workspace.metadata.release]` schema, external checker JSON contract, `plan --json` schema for Quest's LLM `MIGRATE.md` step, and a minimal reusable `stable` workflow example in `release/README.md` (and link `release/README.md` from root [README.md](/README.md)).

Tests: end-to-end integration tests against a local bare git remote plus mock GitHub and crates.io servers verifying (1) patch-only commit auto-bumps, runs `post-bump`, pushes directly to `stable`, tags, and publishes with zero PRs, (2) breaking commit opens one Release PR with structured JSON and publishes nothing until merged, (3) merging that Release PR triggers immediate OIDC publish without proposing a follow-up PR, (4) concurrent advance on `stable` fails cleanly without force-pushing, and (5) `rust2-release run --dry-run` succeeds cleanly against `moq-dev/moq` with measured wall-time recorded in the PR.

## Required

- [Shared-build cargo-semver-checks and external API-diff hook](/quest/m1/release/semver.md) - detects breaking changes and populates structured break diagnostics
- [Manifest bumping, post-bump hooks, and resumable OIDC publishing](/quest/m1/release/bump-and-publish.md) - applies bumps, runs post-bump hooks, and publishes via OIDC
