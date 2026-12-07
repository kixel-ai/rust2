# [M] Replace direct-push run with PR-based release loop, squash notes, and verify

## Goal

Replace `rust2-release run`'s direct App-bypass push and `[workspace.metadata.release].pre-release` hook with a branch-agnostic PR-based release loop that publishes merged `.rust2-release.json` release commits, opens/refreshes one combined auto-merged `fix` PR and separate manual-merge PRs per independent `additive`, `breaking`, or `new` unit, formats squash-merged release commits with one line per included PR, and adds `rust2-release verify` for PR CI / merge-queue validation.

Non-goals: hardcoding a branch name (`main` vs `stable`), keeping the retired direct-push bypass path, or modifying workflows in sibling repositories (`kixel-ai/quest` and `moq-dev/moq` adoption is tracked in their open issues).

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`), superseding the 2026-12-05 direct-push model (`kixel-ai/rust2#1436`) and resolving [kixel-ai/rust2#1486](https://github.com/kixel-ai/rust2/issues/1486):

- ✅ **All three release flows land as regular PRs through full release CI:** replace direct App-bypass push in `run` and drop `[workspace.metadata.release].pre-release` (per [AGENTS.md](/AGENTS.md), breaking changes in place with no compatibility shim) so every release commit (`fix`, `additive`, `breaking`, `new`) passes full branch release CI / merge queue with no ruleset bypass actor (rejected: direct App-bypass push for fixes; keeping dual direct-push and PR modes).
- ✅ **Auto-merge `fix` only; manual merge for `additive`, `breaking`, and `new`:** `run` maintains one bot branch per active release unit (`release/fix`, `release/additive-<root>`, `release/breaking-<root>`, `release/new-<root>`), force-updating each open PR branch from `HEAD` whenever the branch advances, enabling squash auto-merge ONLY on `release/fix`, leaving `additive`/`breaking`/`new` PRs for explicit human merge, and closing obsolete release PRs whose unit is now empty or superseded.
- ✅ **Squash release commits with one line per included PR:** every release PR uses a squash-ready title (`chore(release): <crate> <ver>, ...`) and body listing each included PR/commit as one line (e.g. `- fix(relay): ... (#6986)`), followed by structured `additions` (for additive) and `breaks` (for breaking); `publish` uses the merged release commit's body (with optional `--notes` prefix) when creating GitHub Releases.
- ✅ **PR CI / merge-queue `verify` and safe merged-PR publishing:** add `rust2-release verify` so PR CI / merge queue checks that a release PR's `.rust2-release.json`, manifest versions, `Cargo.lock`, and staged packages still match a fresh plan for that unit against its base + head (rejecting stale release PRs after concurrent landings on the branch, and rejecting forged/under-bumped release PRs). In `run` step 1 (publishing unfinished merged release commits oldest-first), verify each `.rust2-release.json` commit landed through a merged PR targeting the branch (checking merged/closed PRs via GitHub API, closing [#1486](https://github.com/kixel-ai/rust2/issues/1486)'s open-PRs-only bug) and that its recorded versions satisfy the API/plan requirements at that commit before calling `publish` at that exact commit (upload, poll sparse index, push `<crate>-v<version>` tag, register OIDC on first release, create GitHub Release).
- ✅ **Stay branch-agnostic:** `run` continues to operate on whichever release branch is checked out (`stable` or `main`), without hardcoding repository branch topology (rejected: enforcing `stable` or `main` inside `rust2-release`).

Implementation notes:

- Extend `.rust2-release.json` with the unit's `slug` and `flow` alongside `base_sha` and `crates` so `verify` and `run` know which unit a release PR represents.
- In `release/src/github.rs`, add the minimal GitHub API calls needed for PR lifecycle (list/create/update/close PRs by head branch, enable squash auto-merge via GraphQL or REST, query merged PRs for a commit SHA without relying on the open-only `commits/{sha}/pulls` bug from [#1486](https://github.com/kixel-ai/rust2/issues/1486)).
- Preserve `--dry-run` on `run`: build each unit's bumped tree in a scratch worktree and report planned publishes and PR creates/updates/closes without pushing branches or mutating GitHub.
- Update [release/README.md](/release/README.md) (CLI usage, `.rust2-release.json` schema, PR-based workflow YAML without bypass actor, `verify` check in PR CI, removal of `pre-release`).

Tests:

- End-to-end fixture tests in `release/tests/release.rs` against a mock GitHub server and local sparse index covering:
  - Mixed workspace (`fix` + `additive` + `breaking` + `new`) opens one auto-merged `release/fix` PR and separate manual-merge PRs for each independent gated unit, with squash-formatted titles and one-line-per-PR bodies.
  - A `fix` crate depending on a held-back `additive` or `breaking` crate stays out of `release/fix`.
  - Merging `release/fix` causes the next `run` to publish only the fix batch at the merged commit (using the squash commit's notes for GitHub Releases), close/retire `release/fix`, and refresh remaining open gated PRs cleanly from the new `HEAD`.
  - `rust2-release verify` passes a fresh release PR and rejects a stale PR (after another commit changed a crate in the unit) and a forged/under-bumped PR.
  - `run` resumes a partially published merged release commit from its own commit SHA and refuses an unverified direct/forged `.rust2-release.json` commit that did not land via a merged PR.

## Required

- [Partition workspace plans into independent release units and support partial bump](/quest/m1/release-flows/partial-units-and-bump.md) - provides unit partitioning and `bump --unit <slug>` used to construct each release PR

## Closes

- [#1486](https://github.com/kixel-ai/rust2/issues/1486)
