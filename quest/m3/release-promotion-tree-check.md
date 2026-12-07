# [XS] Refuse a release promotion whose queued merge tree differs from the cut's main tree

## Goal

Have `release`'s merge-queue check verify that a promotion PR's merge-group tree matches the promoted `main` commit's tree and fail with an actionable error requiring a fresh `just cut` when an intervening backport changed it. Non-goal: automatically rewriting or re-cutting the promotion commit inside CI.

## Plan

- `sh/cut.py:123` builds `promote/<sha>` with `git commit-tree <sha>^{tree} -p origin/release -p <sha> -m "chore(release): promote main at <sha[:12]>"`. If a backport lands on `release` after the promotion PR opens and edits a file unchanged between the prior `release` tip and `<sha>`, GitHub's merge-commit queue keeps the backported file on `release`, publishing a tree that is not `<sha>`'s.
- Add a check executed on `release` merge groups (via a testable helper under `sh/`, called from `sh/dispatch.sh` or `.github/workflows/queue-build.yml`): when `HEAD` is a merge commit whose second parent (`HEAD^2`, the PR head) is a promotion commit (two parents, second parent on `origin/main`, subject matching `chore(release): promote main at <prefix>`), verify `HEAD^{tree}` equals that recorded `<main_sha>^{tree}` (never substituting `origin/main` tip). If they differ, fail listing the differing paths and instructing the maintainer to close the stale promotion PR and delete `promote/<main_sha>` on `origin` before re-running `just cut <main_sha>` (since `sh/cut.py:128` pushes non-force to `refs/heads/promote/<sha>`).
- Tests: git-repo fixture tests in `sh/` covering (1) a clean promotion passing, (2) a promotion raced by an intervening backport on an unchanged file failing with the mismatched paths, and (3) a normal cherry-pick backport PR onto `release` passing unaffected.

## Closes

- [#1488](https://github.com/kixel-ai/rust2/issues/1488)
