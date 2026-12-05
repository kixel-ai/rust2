# [S] Pin each export's tagged build to a release commit

## Goal

An export's tagged build (`bindings.yml` with a `tag`) refuses a rust2 commit that isn't a cut on
`release`, so every released binding is built by a rust2 whose std versions a release
published exactly as that commit holds them. Untagged builds still take any commit, so a
consumer can try unreleased work such as a new ABI from `main`.

## Plan

[#1415](https://github.com/kixel-ai/rust2/pull/1415) left this open: a tagged build checks that
a registry serves each std version its rust2 checkout holds (`package.py std --published`), not
that it serves those contents, so a build pinned to an intermediate `main` commit can ship glue
for an unreleased change under a released version.

- `bindings.yml`'s facts job, on a tagged build, fails unless the pinned rust2 commit is on
  `release`'s first-parent history (a promotion or backport commit, not any `main` commit a
  promotion merged in), before any build. With
  [the freeze](/quest/m1/release-branch/freeze.md), a `release` commit's std versions match what
  `release` publishes, and `--published` keeps checking that the release has run.
- `ffi/release/README.md`'s Adopting it runs `package.py init` from a checkout of `release`, and
  says to move a pin forward to a newer `release` commit. `init` itself still pins any commit, for
  untagged trials. A caller pinned before this change runs the old builder without the check, so
  rollout moves each existing caller's pin to a `release` commit and adds the caller-side
  check to its workflow (`init` refuses to overwrite one, so by hand or with an `init` option). The
  caller workflow `init` writes runs the same check on a tag before it calls the builder, so a later trial pin to an
  older builder, which lacks the check, can't be tagged either.
- Cover a tagged build pinned to a `main`-only commit failing in facts and one pinned to a
  `release` commit passing, in `package.py`'s tests or by a real `bindings.yml` call.

## Required

- [Freeze](/quest/m1/release-branch/freeze.md) - makes a `release` commit's std versions final
