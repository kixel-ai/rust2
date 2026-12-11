# [XS] Verify the first release cut publishes every std package and kla

## Goal

After the first promotion into the `release` branch carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440), verify that `std.yml` and `kla.yml` publish (or cleanly skip already-published versions for) all 8 kept targets (C#/NuGet and Dart/pub.dev were cut in [delete-unused-ffi-targets](/quest/m0/delete-unused-ffi-targets.md)), and fix any trusted-publisher configuration that rejects the `release`-branch trigger. Non-goal: adding new package registries.

## Plan

- On `HEAD`, `origin/release` is still at `250bf78b9b` (before [PR #1440](https://github.com/kixel-ai/rust2/pull/1440) switched `std.yml` and `kla.yml` to `push: branches: [release]`).
- `@rust2/std` 0.1.0 is on npm, published from `250bf78b9b`, with `std.yml` (`release` environment) as its trusted publisher.
- All eight kept targets alert inside `std.yml` / `kla.yml` (crates.io `rust2-std` and `kla`, npm `@rust2/std`, PyPI `rust2-std`, Maven Central `ai.kixel:rust2-std`, GitHub release `rust2-std-c-v*`, Go tag + `proxy.golang.org`, Swift tag `rust2-std-swift`).
- Fix any registry trusted-publisher setting that still expects a manual dispatch or `main` branch instead of `std.yml`/`kla.yml` + `release` environment, then delete this quest once all 8 targets are verified green.
- Superseded 2026-12-10: the 2026-12-11 NuGet Trusted Publishing setup (`Rust2.Std`) is no longer part of the release cut because C#/Unity was cut in [delete-unused-ffi-targets](/quest/m0/delete-unused-ffi-targets.md), which must land before `just cut` runs so neither NuGet nor `std-pub.yml` (pub.dev) publishes retired packages.
- Decided 2026-12-07 (maintainer, /quest-run): no release now. The maintainer wants ABI 2 perfected and rust2 compiling all of MoQ before any release, so the promotion [PR #1482](https://github.com/kixel-ai/rust2/pull/1482) is closed and its branch deleted (`release` stays at `250bf78b`, nothing published). Rejected: gating the cut in m1; deleting the quest.
- **Cutover onto `rust2-release` and retiring old crate jobs (owns the post-freeze step deferred by [release-multi-workspace](/quest/m2/release-multi-workspace.md)):** once the freeze lifts and [release-multi-workspace](/quest/m2/release-multi-workspace.md) has landed baseline `<crate>-v<version>` tags and the dormant `rust2-release` workflow on `main`, enable `rust2-release run` on `release`, register its trusted publisher for `kla` and `rust2-std`, verify both the initial publish and a second promotion after a bot bump on `release` (confirming [#1486](https://github.com/kixel-ai/rust2/issues/1486) is resolved by `rust2-release run`'s PR-based trust rule), and then delete `.github/workflows/kla.yml` and `std.yml`'s crate job (preventing double-publishing while keeping `std.yml`'s language std package publishers intact). Fixes land on `main` first, since a promotion carries `main`'s tree.

## Waiting

- Maintainer (action): declare ABI 2 final and rust2 compiling all of MoQ (say so in a `/quest-run`); cut no release before then. After that, an agent promotes `main` (carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440)) into the `release` branch with `just cut` and confirms `std.yml` and `kla.yml` succeed across all 8 kept targets (verify via `gh run list --branch release`).

## Required

- [Delete C#/Unity, Dart/Flutter, and React Native targets from rust2-ffi](/quest/m0/delete-unused-ffi-targets.md) - removes `Rust2.Std` (NuGet) and `std-pub.yml` (pub.dev) before the first cut so retired targets never publish permanent versions
- [Deploy ffi/release/site to rust2.kixel.ai on main pushes](/quest/m1/ffi-site-deploy.md) - ensures `rust2.kixel.ai/std/v2?go-get=1` serves ABI 2 before Go's std package publishes

## Closes

- [#1442](https://github.com/kixel-ai/rust2/issues/1442)
