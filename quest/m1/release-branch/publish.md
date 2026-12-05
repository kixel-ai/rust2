# [S] Publish only from the release branch

## Goal

`std.yml` and `kla.yml` publish on each push to `release` (and on a dispatch there, to retry a
failed run), never from `main`, and the `release` environment admits only the `release` branch.
So a merge to `main` releases nothing, and a promotion or backport a maintainer merges releases
every version `release` holds that its registry or tag lacks.

## Plan

- `std.yml` gains `push: branches: [release]` and keeps `workflow_dispatch`. Every job runs only
  on `refs/heads/release` and skips a version already published, as now. Under
  [the freeze](/quest/m1/release-branch/freeze.md), any `release` commit holding a version holds
  the same contents, so publishing from the pushed commit is exact, including a C, Dart, Go, or
  NuGet version an earlier run skipped.
- `kla.yml` moves from `main` pushes touching `kla/Cargo.toml` to every push to `release` plus
  dispatch, publishing when crates.io lacks `kla`'s version. This retires the last path that
  releases on a merge to `main`.
- Change the `release` environment's deployment policy from `main` to `release`. Its trusted
  publishers (crates.io for `rust2-std` and `kla`, nuget.org, npm, PyPI) name the workflow file and
  environment, which stay, so none is registered again; check each registry's configuration
  names no branch. `std-pub.yml` publishes from the Dart tag `std.yml` pushes at the `release`
  commit, under its own `pub` environment, unchanged.
- Reword what told a maintainer to dispatch `std.yml` on `main`: `std.yml`'s header,
  `package.py`'s per-export release errors, `sh/dispatch.sh`, `ffi/release/README.md`,
  `ffi/README.md`, the std package quests that still say `main` (`quest/m1/ffi-rs/std-packages/`), and `ffi/runtime/std/Cargo.toml`'s version comment (with the next
  `rust2-std` bump, since editing it changes the packaged crate).

Workflow files on `release` come from its own commits, so publishing starts with the first
promotion that carries this change, which is a maintainer's first cut. Verify before that: a
dispatch of `std.yml` on `main` stops at the environment before any step runs. After the first
cut, confirm each job published or skipped its version and that every registry serves what
`release` holds.

## Required

- [Freeze](/quest/m1/release-branch/freeze.md) - no PR can change a version while it publishes
