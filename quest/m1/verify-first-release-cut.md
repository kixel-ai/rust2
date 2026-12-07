# [XS] Verify the first release cut publishes every std package and kla

## Goal

After the first promotion into the `release` branch carrying [PR #1440](https://github.com/kixel-ai/rust2/pull/1440), verify that `std.yml`, `kla.yml`, and the fire-and-forget `std-pub.yml` workflow publish (or cleanly skip already-published versions for) all 10 targets, and fix any trusted-publisher configuration that rejects the `release`-branch trigger. Non-goal: adding new package registries.

## Plan

- On `HEAD`, `origin/release` is still at `250bf78b9b` (before [PR #1440](https://github.com/kixel-ai/rust2/pull/1440) switched `std.yml` and `kla.yml` to `push: branches: [release]`).
- `@rust2/std` 0.1.0 is on npm, published from `250bf78b9b`, with `std.yml` (`release` environment) as its trusted publisher.
- Nine of the ten targets alert inside `std.yml` / `kla.yml` (crates.io `rust2-std` and `kla`, NuGet `Rust2.Std`, npm `@rust2/std`, PyPI `rust2-std`, Maven Central `ai.kixel:rust2-std`, GitHub release `rust2-std-c-v*`, Go tag + `proxy.golang.org`, Swift tag `rust2-std-swift`).
- **Important check:** `.github/workflows/std.yml:155` dispatches `std-pub.yml` fire-and-forget (`gh workflow run std-pub.yml`), so a pub.dev OIDC refusal fails `std-pub.yml` without turning `std.yml` red. Check `gh run list --workflow std-pub.yml` explicitly.
- Fix any registry trusted-publisher setting that still expects a manual dispatch or `main` branch instead of `std.yml`/`kla.yml` + `release` environment, then delete this quest once all 10 targets are verified green.

## Waiting

- Maintainer: [PR #1482](https://github.com/kixel-ai/rust2/pull/1482) (`promote/bb511abf4e33...`, head `0f928b9fdf6cbdbc6b82662231c087a6b5541110`) promotes `main` at `bb511abf4e33` into `release`, but `quest merge` refuses to land it until `quest review --base origin/release` settles. After two rounds, two findings stay open (both also in [#1487](https://github.com/kixel-ai/rust2/issues/1487)): re-running a failed publish executes the original commit's code, so a skipped older `rust2-std` patch (`ffi/release/std.py:219`) or `@rust2/std` version (`.github/workflows/std.yml:299`, no explicit npm dist-tag) could not be recovered. No version is skipped in this cut, and a fix must land on `main` first because a promotion carries `main`'s tree. Landing this cut would publish `kla` 0.4.0, `rust2-std` 0.2.0, and every std package at a new ABI line, so how to settle them is a release decision.
  - Accept both findings and land #1482 (Recommended) - nothing skipped today, the fix ships in the next cut, and this cut's verification starts now
  - Fix first: land a `main` PR for #1487, then `just cut` again - the promotion matches main's tree, but the first cut waits for that PR
  - Ask /quest-advice - a fresh approach on the review loop
  - Drop #1482 - keep `release` at `250bf78b` and the cut unpromoted

## Closes

- [#1442](https://github.com/kixel-ai/rust2/issues/1442)
