# [XS] Verify the first release cut publishes every std package

## Goal

After the first promotion into the `release` branch carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440), verify that `std.yml` publishes (or cleanly skips already-published versions for) all 7 kept std targets (C#/NuGet and Dart/pub.dev were cut in delete-unused-ffi-targets; `kla` moved to `kixel-ai/kla`), and fix any trusted-publisher configuration that rejects the `release`-branch trigger. Non-goal: adding new package registries.

## Plan

- On `HEAD`, `origin/release` is still at `250bf78b9b` (before [PR #1440](https://github.com/kixel-ai/rust2/pull/1440) switched `std.yml` and `kla.yml` to `push: branches: [release]`).
- `@rust2/std` 0.1.0 is on npm, published from `250bf78b9b`, with `std.yml` (`release` environment) as its trusted publisher.
- All seven kept targets alert inside `std.yml` (crates.io `rust2-std`, npm `@rust2/std`, PyPI `rust2-std`, Maven Central `ai.kixel:rust2-std`, GitHub release `rust2-std-c-v*`, Go tag + `proxy.golang.org`, Swift tag `rust2-std-swift`).
- Fix any registry trusted-publisher setting that still expects a manual dispatch or `main` branch instead of `std.yml` + `release` environment, then delete this quest once all 7 targets are verified green.
- Superseded 2026-12-10: the 2026-12-11 NuGet Trusted Publishing setup (`Rust2.Std`) is no longer part of the release cut because C#/Unity was cut in delete-unused-ffi-targets, which must land before `just cut` runs so neither NuGet nor `std-pub.yml` (pub.dev) publishes retired packages.
- Decided 2026-12-07 (maintainer, /quest-run): no release now. The maintainer wants ABI 2 perfected and rust2 compiling all of MoQ before any release, so the promotion [PR #1482](https://github.com/kixel-ai/rust2/pull/1482) is closed and its branch deleted (`release` stays at `250bf78b`, nothing published). Rejected: gating the cut in m1; deleting the quest.
- **Cutover onto `rust2-release` and retiring old crate jobs (the post-freeze step deferred by the multi-workspace `rust2-release` PR):** once the freeze lifts (the baseline `rust2-std-v0.1.1`..`v0.1.5` tags are pushed; 0.1.0's publish commit is not in the repository, which `rust2-release` skips with a warning), enable `.github/workflows/release.yml` on `release` (today a manual-only `run --dry-run`: add `push: branches: [release]`, the `release` environment with `id-token: write`, a release GitHub App's token and bot login, and drop `--dry-run`), register its trusted publisher for `rust2-std`, and delete `std.yml`'s crate job in that same change (so no push starts both, and every published version gets its `rust2-std-v<version>` tag from `rust2-release`, which later plans require), keeping `std.yml`'s language std package publishers intact; then verify both the initial publish and a second promotion after a bot bump on `release` (confirming [#1486](https://github.com/kixel-ai/rust2/issues/1486) is resolved by `rust2-release run`'s PR-based trust rule). Fixes land on `main` first, since a promotion carries `main`'s tree.

- **Zlib cutover:** Keep planning and verification unprivileged with `bash web/zlib/release.sh` so every scratch checkout has its matching browser asset. Gate the separate zlib publisher on the landed zlib record. Before the general publisher runs, switch `package.py verify` to `package.py publish` in that record’s release job with a prebuilt `rust2-release`, the release App and OIDC. Never let a failed archive job fall through to Cargo publication. Check the registry digest against the build job, the release tag and the packaged WASM. See [Releases](/CONTRIBUTING.md#releases).

## Waiting

- Maintainer (action): At cutover authorize the first rust2-zlib upload and trusted-publisher registration for release.yml in the release environment. Verify the registration on crates.io, then retire the bootstrap token.

- Maintainer (action): declare ABI 2 final and rust2 compiling all of MoQ (say so in a `/quest-run`); cut no release before then. After that, an agent promotes `main` (carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440)) into the `release` branch with `just cut` and confirms `std.yml` succeeds across all 7 kept targets (verify via `gh run list --branch release`).

## Closes

- [#1442](https://github.com/kixel-ai/rust2/issues/1442)
