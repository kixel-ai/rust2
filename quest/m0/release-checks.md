# [M] Every rust2 release candidate runs its release checks before it ships

## Goal

Nothing rust2 publishes ships until the repository's release checks pass on the exact commit
that ships. The release checks are one reusable workflow, `.github/workflows/release-checks.yml`,
that rust2 owns: its nightly suites less interop, weekly-only, and slow signal-only suites.
rust2 adopts kixel-ai/quest's release candidate checks
([kixel-ai/quest#1154](https://github.com/kixel-ai/quest/pull/1154), its
`quest/m0/ci/release-candidate-checks.md`):

- **Release pull requests:** a pull request whose source or target matches `RISK.md`'s
  `## Releases` (a release-plz pull request into `main`, a `main -> release` promotion, or a
  backport into `release`) is built alone by the merge queue, which runs
  `release-checks.yml` on that candidate before it lands: "run the nightly after hitting the
  merge button".
- **Direct cuts:** a cron, tag, or dispatch publish calls `release-checks.yml` on the commit
  it publishes, and publishes only when it passes.

## Plan

Decided by the maintainer on 2026-12-01 (settling the per-repository plans in
[kixel-ai/quest#1154](https://github.com/kixel-ai/quest/pull/1154)):

- ✅ Every release candidate runs the release checks itself (rejected: releasing only a
  commit a scheduled batch found green, which supersedes the 2026-11-30 plan to publish only
  nightly-green commits; there is no nightly-green check, newest-green cron cut, or carried
  verdict).
- ✅ The release checks exclude interop and weekly suites, which stay signal; interop never
  gates a release.
- ✅ A red release check blocks the release until fixed, with no quarantine list (from
  2026-11-30, now applied to the candidate's own checks).
- ✅ Aim the release checks at about 20 minutes, not a hard gate, planned in
  [release-check time](/quest/m0/release-checks-time.md).

rust2's release paths:

- No release pull request exists today: rust2 has no release-plz and no `release` branch.
  Add `RISK.md` (missing here) with a `## Releases` section that says so in quest's grammar,
  so `kixel.quest release` passes every candidate as "not a release" until one exists. Check
  that `quest review` reads a `RISK.md` holding only that section the same as no file.
- Direct cuts: rust2-std's crates.io publish, `std.yml` on a push to `main`
  ([std-publish](/quest/m1/ffi-rs/std-publish.md), open as
  [#1145](https://github.com/kixel-ai/rust2/pull/1145)), and the `@rust2/std` packages
  ([std-packages](/quest/m1/ffi-rs/std-packages/README.md), open as
  [#1147](https://github.com/kixel-ai/rust2/pull/1147)). Settled from review (round 3 on
  this plan): a publish path is gated from its first enabled run. Whichever lands first,
  `std.yml` never publishes without calling `release-checks.yml` on its commit: if #1145 or
  #1147 lands first, its publish job stays disabled until this quest's workflow exists, and
  this quest enables it.
- moq's packages publish from moq through rust2's reusable `bindings.yml`; moq's own
  release checks gate those. rust2's release checks include Binding packages, which tests
  that reusable workflow.

`release-checks.yml`'s suites at first, from [nightly-batch](/quest/m0/nightly-batch.md)'s
`batch` tier less what is slow signal (the cuts and their times are
[release-check time](/quest/m0/release-checks-time.md)'s):

- In: Gate, Binding packages, Packages, Stage moq's API and the moq export (export, NativeAOT,
  Clang), the C++ compilers (MSVC, Apple Clang), Kotlin on Android without its bench steps,
  React Native (Hermes, Android, iOS), Web binding in browsers, and the sanitizers without
  Miri.
- Out, signal only: Miri, Shapes, the protocol's long scripts, Census, Dispatch coverage,
  the crate corpus, every bench (Benchmark, Bench the bindings, Valgrind's counts, Android's
  bench), and Unity, whose secrets deploy only from `main`'s `unity` environment.

Validate: a dispatch of `std.yml` on a commit whose release checks fail publishes nothing,
and one on a passing commit publishes; a pull request into `main` is reported "not a
release" without waiting.

## Waiting

- kixel-ai/quest: quest/m0/ci/release-candidate-checks.md lands; check it is deleted on main

## Related

- [Nightly batch](/quest/m0/nightly-batch.md) - the signal-only batches no release reads
- [Release-check time](/quest/m0/release-checks-time.md) - makes these checks fast
