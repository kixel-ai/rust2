# [XS] Verify the first release cut publishes every std package and kla

## Goal

After the first promotion into the `release` branch carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440), verify that `std.yml`, `kla.yml`, and the fire-and-forget `std-pub.yml` workflow publish (or cleanly skip already-published versions for) all 10 targets, and fix any trusted-publisher configuration that rejects the `release`-branch trigger. Non-goal: adding new package registries.

## Plan

- On `HEAD`, `origin/release` is still at `250bf78b9b` (before [PR #1440](https://github.com/kixel-ai/rust2/pull/1440) switched `std.yml` and `kla.yml` to `push: branches: [release]`).
- `@rust2/std` 0.1.0 is on npm, published from `250bf78b9b`, with `std.yml` (`release` environment) as its trusted publisher.
- Nine of the ten targets alert inside `std.yml` / `kla.yml` (crates.io `rust2-std` and `kla`, NuGet `Rust2.Std` verifying `https://www.nuget.org/packages/Rust2.Std/<version>` resolves, npm `@rust2/std`, PyPI `rust2-std`, Maven Central `ai.kixel:rust2-std`, GitHub release `rust2-std-c-v*`, Go tag + `proxy.golang.org`, Swift tag `rust2-std-swift`).
- **Important check:** `.github/workflows/std.yml:155` dispatches `std-pub.yml` fire-and-forget (`gh workflow run std-pub.yml`), so a pub.dev OIDC refusal fails `std-pub.yml` without turning `std.yml` red. Check `gh run list --workflow std-pub.yml` explicitly and verify `https://pub.dev/packages/rust2_std` resolves at the bumped Dart version (absorbing the former `m1/ffi-rs/std-packages/dart.md` verification, retired 2026-12-10).
- Fix any registry trusted-publisher setting that still expects a manual dispatch or `main` branch instead of `std.yml`/`kla.yml` + `release` environment, then delete this quest once all 10 targets are verified green.
- Decided 2026-12-11 (maintainer, `/quest-yolo`): NuGet Trusted Publishing policy `rust2-std` (owner `kixelated`, glob `Rust2.Std`, `kixel-ai/rust2`, `std.yml`, environment `release`) and repository variable `NUGET_USER=kixelated` are live and verified, so NuGet setup needs no further step; `Rust2.Std` is unowned and publishes directly at the first cut (rejected: a manual NuGet Support `Rust2.*` prefix reservation).
- Decided 2026-12-07 (maintainer, /quest-run): no release now. The maintainer wants ABI 2 perfected and rust2 compiling all of MoQ before any release, so the promotion [PR #1482](https://github.com/kixel-ai/rust2/pull/1482) is closed and its branch deleted (`release` stays at `250bf78b`, nothing published). Rejected: gating the cut in m1; deleting the quest.
- **Cutover onto `rust2-release` and retiring old crate jobs (owns the post-freeze step deferred by [release-multi-workspace](/quest/m2/release-multi-workspace.md)):** once the freeze lifts and [release-multi-workspace](/quest/m2/release-multi-workspace.md) has landed baseline `<crate>-v<version>` tags and the dormant `rust2-release` workflow on `main`, enable `rust2-release run` on `release`, register its trusted publisher for `kla` and `rust2-std`, verify both the initial publish and a second promotion after a bot bump on `release` (confirming [#1486](https://github.com/kixel-ai/rust2/issues/1486) is resolved by `rust2-release run`'s PR-based trust rule), and then delete `.github/workflows/kla.yml` and `std.yml`'s crate job (preventing double-publishing while keeping `std.yml`'s language std package publishers intact). Fixes land on `main` first, since a promotion carries `main`'s tree.

## Waiting

- Maintainer (action): declare ABI 2 final and rust2 compiling all of MoQ (say so in a `/quest-run`); cut no release before then. After that, an agent promotes `main` (carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440)) into the `release` branch with `just cut` and confirms `std.yml`, `kla.yml`, and `std-pub.yml` succeed across all 10 targets (verify via `gh run list --branch release` and `gh run list --workflow std-pub.yml`).

## Required

- [Deploy ffi/release/site to rust2.kixel.ai on main pushes](/quest/m1/ffi-site-deploy.md) - ensures `rust2.kixel.ai/std/v2?go-get=1` serves ABI 2 before Go's std package publishes

## Closes

- [#1442](https://github.com/kixel-ai/rust2/issues/1442)
