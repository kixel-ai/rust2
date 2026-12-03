# [M] Manifest bumping, post-bump hooks, and resumable OIDC publishing

## Goal

Implement `rust2-release bump` and `rust2-release publish` to apply planned version updates surgically to Cargo manifests and `Cargo.lock` without running `cargo update`, execute repo `post-bump` hooks, preflight `cargo package --locked` / `cargo publish --dry-run`, and publish crates topologically via crates.io Trusted Publishing (OIDC) with git tags and GitHub Releases, without touching `CHANGELOG.md`.

Non-goals: maintaining per-crate `CHANGELOG.md` files, running `cargo update` on external dependencies, or calling LLMs.

## Plan

Builds on [the deterministic planner](/quest/m1/release/planner.md) for [rust2-release](/quest/m1/release/README.md):

- **Surgical manifest and lockfile bumping (`rust2-release bump`):**
  - Edit workspace and crate `Cargo.toml` files using `toml_edit`, preserving formatting, comments, and table ordering (compatible with `cargo sort`).
  - Update `[package].version` for each bumped crate and update matching `[workspace.dependencies]` and direct path-dependency version requirements for bumped workspace crates (leaving compatible requirements untouched when a dependency only took a patch bump, or advancing to the new version when required by a breaking bump or explicit pin).
  - Refresh `Cargo.lock` ONLY for workspace crate versions (`cargo metadata` / `cargo update --workspace --offline` or surgical lock update verified by `cargo metadata --locked`) so external dependencies in `Cargo.lock` are never mutated during a release.
  - Run any configured `[workspace.metadata.release].post-bump` command (such as `just rs cargo-nix`) before verification.
  - Run `cargo publish --workspace --dry-run --locked` (or `cargo package --workspace --locked`, which packages unpublished workspace siblings together through Cargo's local workspace overlay rather than resolving sibling versions against crates.io or relying on per-crate `--allow-dirty`) before returning success, restoring all modified files atomically if any step fails.
  - Never create or edit `CHANGELOG.md`.
- **Resumable topological OIDC publishing and per-crate finalization (`rust2-release publish`):**
  - Accept an explicit target commit/batch record (defaulting to `HEAD`, or a recorded release commit SHA when resuming an older batch after `stable` advanced) and order its crates topologically by workspace normal/build dependencies.
  - For each crate in topological order, enforce three ordered milestones for that batch's exact recorded commit and version so a mid-batch crash resumes cleanly at the original commit without skipping downstream triggers or tagging newer source:
    1. **Registry upload:** if the recorded version is not yet on the crates.io sparse index, acquire a short-lived crates.io token via GitHub Actions OIDC (`ACTIONS_ID_TOKEN_REQUEST_URL` / `ACTIONS_ID_TOKEN_REQUEST_TOKEN` exchanged at crates.io's Trusted Publishing endpoint, with `CARGO_REGISTRY_TOKEN` supported only as an explicit fallback for initial first-time crate publishes before Trusted Publishing can be registered), publish the crate from that recorded commit, and poll the crates.io sparse index (with bounded timeout and backoff) until the version is visible.
    2. **Git tag (only after crates.io visibility):** create and push `<crate>-v<version>` pointing to the recorded release commit ONLY after step (1) confirms visibility on crates.io (so tag-triggered binary/FFI workflows like `moq-relay-v*` and `moq-ffi-v*` never ship artifacts for a version that failed to publish or from a later commit). On resume, skip tags already pointing to that recorded commit and fail loudly if a tag already points to a different commit.
    3. **GitHub Release:** ensure a GitHub Release exists for `<crate>-v<version>` (creating it with GitHub's generated release notes or optional notes file from a breaking Release PR if missing, skipping cleanly if it already exists).
  - Never treat "all crates are on crates.io" as done while any crate in the recorded batch still lacks its remote tag (on that commit) or GitHub Release.

Tests: fixture workspace tests covering (1) `toml_edit` formatting/comment preservation and `Cargo.lock` external-dependency invariance, (2) `post-bump` hook execution and full file rollback when the hook or packaging dry-run fails, (3) topological publish ordering where each tag is pushed strictly after crates.io sparse-index visibility (verifying no tag is pushed if OIDC publish fails), (4) idempotent resume when crates.io upload succeeded for all crates but the process exited before pushing the last tag or creating its GitHub Release, (5) OIDC token exchange against a mock OIDC + crates.io token endpoint, and (6) refusal when a release tag already exists on a different commit.

## Required

- [Workspace change detection, shared-minor version groups, and deterministic plan](/quest/m1/release/planner.md) - defines the `Plan` input and `[workspace.metadata.release]` configuration
