# [M] Replace direct-push run with PR-based release loop, release notes, and verify

## Goal

Replace `rust2-release run`'s direct App-bypass push and `[workspace.metadata.release].pre-release` hook with a branch-agnostic PR-based release loop that publishes merged `.rust2-release.json` release commits, opens/refreshes one combined auto-merged `fix` PR and separate manual-merge PRs per independent `additive`, `breaking`, or `new` unit, records per-crate one-line-per-PR release notes (surviving both squash and merge-commit queues), and adds `rust2-release verify` for merge-queue / PR CI validation.

Non-goals: hardcoding a branch name (`main` vs `stable`), keeping the retired direct-push bypass path, or modifying workflows in sibling repositories (`kixel-ai/quest` and `moq-dev/moq` adoption is tracked in their open issues).

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`), superseding the 2026-12-05 direct-push model (`kixel-ai/rust2#1436`) and resolving [kixel-ai/rust2#1486](https://github.com/kixel-ai/rust2/issues/1486):

- ✅ **All three release flows land as regular PRs through full release CI:** replace direct App-bypass push in `run` and drop `[workspace.metadata.release].pre-release` (per [AGENTS.md](/AGENTS.md), breaking changes in place with no compatibility shim) so every release commit (`fix`, `additive`, `breaking`, `new`) passes full branch release CI / merge queue with no ruleset bypass actor (rejected: direct App-bypass push for fixes; keeping dual direct-push and PR modes).
- ✅ **Auto-merge `fix` only; manual merge for `additive`, `breaking`, and `new`:** `run` maintains one bot branch per active release unit under a non-colliding prefix `release-pr/<target-branch>/<slug>` (or `release-pr/<target-branch>/<workspace-slug>/<slug>` when not at repo root, so `refs/heads/release` never collides with the bot's refs), enables auto-merge using the target branch/queue's configured merge method ONLY on the `fix` PR, leaves `additive`/`breaking`/`new` PRs for explicit human merge, refreshes a gated PR branch only when its unit's planned output, manifests, or mergeability actually changed (preserving maintainer approvals across unrelated branch advances), and closes obsolete release PRs whose unit is now empty or superseded.
- ✅ **One-line-per-PR notes surviving both squash and merge-commit queues:** every release PR uses a clear title (`chore(release): <crate> <ver>, ...`) and body listing each included PR/commit as one line (e.g. `- fix(relay): ... (#6986)`), followed by structured `additions` (for additive) and `breaks` (for breaking). Because some release queues (like `rust2`'s `release` branch) land merge commits rather than squash commits, `.rust2-release.json` also stores per-crate release notes (filtered to each crate's own `commits`, `additions`, and `breaks`) so `publish` attaches exact per-crate notes to each GitHub Release regardless of landing strategy (and without leaking sibling crates' lines from a combined `fix` PR).
- ✅ **Merge-queue / PR CI `verify` and strict merged-PR trust rule:** add `rust2-release verify` so the branch's merge queue (or PR CI) checks that a release PR's `.rust2-release.json`, manifest versions, `Cargo.lock`, and staged packages still match a fresh plan for that unit against the current target tip + PR head (rejecting stale release PRs after concurrent changes to the unit or its dependencies, and rejecting forged/under-bumped release PRs). In `run` step 1 (publishing unfinished merged release commits oldest-first), trust a first-parent commit that changed `.rust2-release.json` ONLY when:
  1. GitHub reports it landed from a merged PR targeting the checked-out branch (querying closed/merged PRs via GitHub API, fixing [#1486](https://github.com/kixel-ai/rust2/issues/1486)'s open-PRs-only bug),
  2. that PR was authored by `--bot` and its head branch matches `release-pr/<branch>/...` consistent with the record's `slug` and `flow` (rejecting promotions, `stable -> main` back-merges, and non-bot PRs carrying an older `.rust2-release.json`), and
  3. its recorded batch versions satisfy a fresh plan at that commit (dropping the old `parents == [record.base_sha]` check so both merge-queue merge commits and squash commits landed after unrelated branch advances are trusted cleanly).
  Then call `publish` at that exact commit (upload, poll sparse index, push `<crate>-v<version>` tag, register OIDC on first release, create GitHub Release with that crate's recorded notes).
- ✅ **Stay branch-agnostic:** `run` continues to operate on whichever release branch is checked out (`stable` or `main`), supporting both squash and merge-commit queues without hardcoding repository branch topology (rejected: enforcing `stable` or `main` inside `rust2-release`).

Implementation notes:

- Extend `.rust2-release.json` with `slug`, `flow`, and per-crate `notes` (each crate's one-line-per-PR bullets plus its `additions`/`breaks`) alongside `crates` (dropping the single-parent `base_sha` assumption from direct-push `run`), so `verify`, `run`, and `publish` work identically on squash and merge-commit queues.
- In `release/src/github.rs`, add the minimal GitHub API calls needed for PR lifecycle (list/create/update/close PRs by head branch, enable auto-merge matching the target branch/queue's merge strategy via GraphQL/REST, and query merged PRs for a commit SHA without relying on open-only `commits/{sha}/pulls`).
- Preserve `--dry-run` on `run`: build each unit's bumped tree in a scratch worktree and report planned publishes and PR creates/updates/closes without pushing branches or mutating GitHub.
- Update [release/README.md](/release/README.md) (CLI usage, `.rust2-release.json` schema, `release-pr/<branch>/<slug>` branch naming, PR-based workflow YAML without bypass actor, `verify` check in merge-queue / PR CI, removal of `pre-release`).

Tests:

- End-to-end fixture tests in `release/tests/release.rs` against a mock GitHub server and local sparse index covering:
  - Mixed workspace (`fix` + `additive` + `breaking` + `new`) opens one auto-merged `release-pr/<branch>/fix` PR (coexisting cleanly with a `release` branch) and separate manual-merge PRs for each independent unblocked gated unit, with one-line-per-PR bodies and per-crate notes in `.rust2-release.json`.
  - A crate depending on a held-back `additive` or `breaking` crate stays blocked until the upstream unit publishes.
  - Merging `release-pr/<branch>/fix` (tested under both squash and merge-commit landings) causes the next `run` to publish only the fix batch at the merged commit with per-crate GitHub Release notes (no sibling crate leakage), close/retire the fix PR, and leave an unchanged gated PR untouched so its approvals stay intact (refreshing it only when its unit changes).
  - `rust2-release verify` passes a fresh release PR and rejects a stale PR (after another commit changed a crate in the unit) and a forged/under-bumped PR.
  - `run` resumes a partially published merged release commit from its own commit SHA and refuses both a direct/forged `.rust2-release.json` commit and a promotion or back-merge PR whose head is not a bot `release-pr/<branch>/<slug>` branch.

## Required

- [Partition workspace plans into independent release units and support partial bump](/quest/m1/release-flows/partial-units-and-bump.md) - provides unit partitioning and `bump --unit <slug>` used to construct each release PR

## Closes

- [#1486](https://github.com/kixel-ai/rust2/issues/1486)
