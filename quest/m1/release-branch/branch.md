# [S] Create the release branch, its merge queue, and a cut command

## Goal

rust2 has a protected `release` branch that changes only through its merge queue, and
`just cut [<main-sha>]` opens the promotion PR that cuts a release: a pinned `main` commit into
`release`, as a merge commit, whose body lists each package version `release` doesn't hold yet.
CONTRIBUTING.md says how to cut a release and how to backport a fix.

## Plan

- Create `release` at the commit the last `std.yml` publish ran on (rust2-std 0.1.5's), so it
  holds what crates.io serves for rust2-std. A language package version it holds that no
  registry has yet publishes as it stands at the first cut, once
  [publishing](/quest/m1/release-branch/publish.md) reaches `release`.
- `queue.yml` and `queue-build.yml` run on `release`'s pull requests and merge groups, as on
  `main`'s, with the merge group's own base. Keep calling `main`'s copy of `queue-build.yml`, which the
  runner group admits, and widen its "Require main's merge queue" guard to `release`'s merge groups
  (`gh-readonly-queue/release/`), which a maintainer also picks, so they may write the mbx store.
- Run dotfiles' `repo-settings` for rust2 so `release` takes the fleet's Release branch ruleset
  (merge commits from `main`, no force push, `Queue build / Build` required), and confirm with
  `repo-settings check`. A gap in `repo-settings` for a repository with a merge queue on its
  release branch is a `repo-settings` change, filed in dotfiles, not a per-repository ruleset.
- `just cut` pushes `promote/<sha>` (default: `origin/main`'s tip) and opens the PR into
  `release`, or prints the same preview with `--dry-run`. The preview compares `release`'s tip
  with the candidate: each std package in `ffi/release/std.json`, `rust2-std`, and `kla` whose
  version changes, marking a new ABI line. A preview that can't be computed fails the cut.
- A backport is a PR into `release` that cherry-picks a `main` commit, with the patch bump
  [the freeze](/quest/m1/release-branch/freeze.md) requires. When `main` holds the same version
  the backport freezes, a `main` PR bumps it past that version first, so `main`'s queue keeps
  passing. A promotion merging `main` over a
  backport resolves conflicts toward `main`.

Verify `just cut --dry-run` against the real `release`, and that `queue-build.yml`'s build runs
on a `release` merge group: the first promotion a maintainer picks does, so the PR names that
check as pending until then.
