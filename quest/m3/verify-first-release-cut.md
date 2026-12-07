# [XS] Verify the first release cut publishes every std package and kla

## Goal

After the first promotion into the `release` branch carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440), verify that `std.yml`, `kla.yml`, and the fire-and-forget `std-pub.yml` workflow publish (or cleanly skip already-published versions for) all 10 targets, and fix any trusted-publisher configuration that rejects the `release`-branch trigger. Non-goal: adding new package registries.

## Plan

- On `HEAD`, `origin/release` is still at `250bf78b9b` (before [PR #1440](https://github.com/kixel-ai/rust2/pull/1440) switched `std.yml` and `kla.yml` to `push: branches: [release]`).
- `@rust2/std` 0.1.0 is on npm, published from `250bf78b9b`, with `std.yml` (`release` environment) as its trusted publisher.
- Nine of the ten targets alert inside `std.yml` / `kla.yml` (crates.io `rust2-std` and `kla`, NuGet `Rust2.Std`, npm `@rust2/std`, PyPI `rust2-std`, Maven Central `ai.kixel:rust2-std`, GitHub release `rust2-std-c-v*`, Go tag + `proxy.golang.org`, Swift tag `rust2-std-swift`).
- **Important check:** `.github/workflows/std.yml:155` dispatches `std-pub.yml` fire-and-forget (`gh workflow run std-pub.yml`), so a pub.dev OIDC refusal fails `std-pub.yml` without turning `std.yml` red. Check `gh run list --workflow std-pub.yml` explicitly.
- Fix any registry trusted-publisher setting that still expects a manual dispatch or `main` branch instead of `std.yml`/`kla.yml` + `release` environment, then delete this quest once all 10 targets are verified green.
- Decided 2026-12-07 (maintainer, /quest-run): no release now. The maintainer wants ABI 2 perfected and rust2 compiling all of MoQ before any release, so the promotion [PR #1482](https://github.com/kixel-ai/rust2/pull/1482) is closed and its branch deleted (`release` stays at `250bf78b`, nothing published). Rejected: gating the cut in m1; deleting the quest.
- Open follow-ups the next cut inherits, filed from the closed promotion's review: [#1486](https://github.com/kixel-ai/rust2/issues/1486) (owned by [pr-loop-and-verify](/quest/m1/release-flows/pr-loop-and-verify.md)), [#1487](https://github.com/kixel-ai/rust2/issues/1487) (owned by [release-std-recover-skipped](/quest/m3/release-std-recover-skipped.md)), [#1488](https://github.com/kixel-ai/rust2/issues/1488) (owned by [release-promotion-tree-check](/quest/m3/release-promotion-tree-check.md)), and [#1489](https://github.com/kixel-ai/rust2/issues/1489) (owned by [release-cut-review-leftovers](/quest/m3/release-cut-review-leftovers.md)). Fixes land on `main` first, since a promotion carries `main`'s tree.

## Waiting

- Maintainer (action): declare ABI 2 final and rust2 compiling all of MoQ (say so in a `/quest-run`); cut no release before then. After that, an agent promotes `main` (carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440)) into the `release` branch with `just cut` and confirms `std.yml`, `kla.yml`, and `std-pub.yml` succeed across all 10 targets (verify via `gh run list --branch release` and `gh run list --workflow std-pub.yml`).

## Required

- [Deploy ffi/release/site to rust2.kixel.ai on main pushes](/quest/m1/ffi-site-deploy.md) - ensures `rust2.kixel.ai/std/v2?go-get=1` serves ABI 2 before Go's std package publishes
- [Recover a skipped or older-line std version on re-run](/quest/m3/release-std-recover-skipped.md) - re-runs execute the original commit's code, so recovery fixes must land before the first cut
- [Refuse a release promotion whose queued merge tree differs from the cut's main tree](/quest/m3/release-promotion-tree-check.md) - guards promotion merges into `release`
- [Fix Kotlin std_central 429 failures and stale origin/release fetches in sh/dispatch.sh](/quest/m3/release-cut-review-leftovers.md) - avoids `repo1.maven.org` 429 stalls during `std.yml`'s Kotlin publish and stale freeze checks

## Closes

- [#1442](https://github.com/kixel-ai/rust2/issues/1442)
