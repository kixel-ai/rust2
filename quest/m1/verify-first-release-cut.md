# [XS] Verify the first release cut publishes every std package and kla

## Goal

After the first promotion into the `release` branch carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440), verify that `std.yml`, `kla.yml`, and the fire-and-forget `std-pub.yml` workflow publish (or cleanly skip already-published versions for) all 10 targets, and fix any trusted-publisher configuration that rejects the `release`-branch trigger. Non-goal: adding new package registries.

## Plan

- On `HEAD`, `origin/release` is still at `250bf78b9b` (before [PR #1440](https://github.com/kixel-ai/rust2/pull/1440) switched `std.yml` and `kla.yml` to `push: branches: [release]`).
- Nine of the ten targets alert inside `std.yml` / `kla.yml` (crates.io `rust2-std` and `kla`, NuGet `Rust2.Std`, npm `@rust2/std`, PyPI `rust2-std`, Maven Central `ai.kixel:rust2-std`, GitHub release `rust2-std-c-v*`, Go tag + `proxy.golang.org`, Swift tag `rust2-std-swift`).
- **Important check:** `.github/workflows/std.yml:155` dispatches `std-pub.yml` fire-and-forget (`gh workflow run std-pub.yml`), so a pub.dev OIDC refusal fails `std-pub.yml` without turning `std.yml` red. Check `gh run list --workflow std-pub.yml` explicitly.
- Fix any registry trusted-publisher setting that still expects a manual dispatch or `main` branch instead of `std.yml`/`kla.yml` + `release` environment, then delete this quest once all 10 targets are verified green.

## Required

- [Publish @rust2/std's first version to npm](/quest/m1/ffi-rs/std-packages/npm-bootstrap.md) - `@rust2/std` and its npm trusted publisher must exist before `std.yml`'s web job can publish on a `release` cut

## Waiting

- Maintainer (action): promote `main` (carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440)) into the `release` branch, then confirm `std.yml`, `kla.yml`, and `std-pub.yml` succeed across all 10 targets (verify via `gh run list --branch release` and `gh run list --workflow std-pub.yml`).

## Closes

- [#1442](https://github.com/kixel-ai/rust2/issues/1442)
