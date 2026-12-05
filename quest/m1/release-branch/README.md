# Cut releases from a release branch

## Goal

A maintainer cuts a rust2 release by merging a promotion of a `main` commit into the
`release` branch through that branch's merge queue, and nothing else releases anything. Every
package rust2 publishes (the `rust2-std` and `kla` crates, and each language's std package)
publishes from `release`, a version `release` holds never changes, and an export's tagged build
pins a `release` commit. `main` stays free to gather unreleased work, such as a new ABI, until a
maintainer promotes it.

Non-goals: moving rust2's crates onto `rust2-release`
([release-multi-workspace](/quest/m2/ts-release/release-multi-workspace.md) does), Kixel
Quest's shared promotion refresh, scheduled publish, and back-sync (rust2 adopts them when
[kixel-ai/quest](https://github.com/kixel-ai/quest/blob/main/quest/m0/ci/release-check-target.md)
ships them), and release notes.

## Plan

The maintainer said on 2026-12-05: "Don't release anything. Maybe make a WIP ABI. Only release
when we've got all of our changes. We need a way of cutting releases."
[#1415](https://github.com/kixel-ai/rust2/pull/1415) stopped `std.yml` publishing on merge, and
[#1358](https://github.com/kixel-ai/rust2/pull/1358) lands ABI 2 on `main` as unreleased work in
progress.

Decided 2026-12-05 (agent, maintainer-authorized `/quest-plan`):

- ✅ One cut, the promotion: a maintainer merges a pinned `main` commit into `release` (a merge
  commit, through `release`'s merge queue), and each publisher runs on `release` (rejected:
  dispatching `std.yml` on `main` with a queue freeze while it runs, as
  [#1414](https://github.com/kixel-ai/rust2/issues/1414) suggested, which still lets exports pin
  any `main` commit and gives no backport path while `main` holds a new ABI; tagging a `main`
  commit per release, which freezes nothing and has no backport path; a branch per release, which
  the fleet's rulesets don't cover).
- ✅ Name the branch `release`, as dotfiles' `repo-settings` (`RELEASE_BRANCH`) and moq name it,
  following the fleet if Kixel Quest's planned rename to `stable` lands (rejected: `stable` now,
  ahead of `repo-settings`).
- ✅ Released means "`release` holds it", read from git, not from each registry or tag
  (rejected: today's `std_released` registry and tag probes, which race a running publish and
  miss C, Dart, Go, and NuGet versions a run already skipped).
- ✅ Each publisher stays its own workflow on `release`: `rust2-release` for crates once they
  move to it, `std.yml` for the language packages, which `rust2-release` leaves to their own
  publishers by design, and a pinned `release` commit for exports (rejected: folding the
  language packages and exports into `rust2-release run`, which only versions Cargo packages;
  a separate dispatch per publisher).
- ✅ Publishing runs on each push to `release`, every one of which a maintainer merged, and a
  dispatch retries a failed run (rejected: Kixel Quest's 6-hourly scheduled publish now, which
  needs a dispatcher on `main` and batches nothing a maintainer didn't already batch; dispatch
  only, which a maintainer forgets).
- ✅ No automated `release -> main` back-sync: `release` only takes promotions of `main` and
  cherry-picks of `main` commits, so a promotion resolves any conflict toward `main` (rejected:
  Kixel Quest's back-sync PR now).

A release holding a new ABI waits for that ABI's
[snapshot and API checks](/quest/m1/ffi-rs/std-abi2-checks.md), since `abi.txt` can't change
within an ABI `release` holds.
