# [S] Bootstrap and ship prebuilt rust2-ts 0.1.0 via crates.io and crabx

## Goal

`rust2-driver` `0.1.0` and `rust2-ts` `0.1.0` are published on crates.io with Trusted Publishing enforced, `crabx` publishes attested prebuilt archives for Linux (`x86_64` and `aarch64` glibc), macOS (`arm64`), and Windows (`x86_64`) without repeating CI builds, and `crabx rust2-ts --out <dir>` works end-to-end on a clean non-Nix machine.

Non-goals: publishing `rust2-ffi`, `rust2-pub`, or `rust2-lean`, or publishing the `rs.ts` runtime to npm.

## Plan

Completes [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Bootstrap `0.1.0` on crates.io:**
  - Flip `publish = true` and set `version = "0.1.0"` on `rust2-driver` and `rust2-ts` (using a crates.io version requirement beside `path = "../driver"`).
  - Publish `rust2-driver` `0.1.0`, wait for sparse-index visibility, then publish `rust2-ts` `0.1.0` using Bitwarden Secrets Manager's `cargo-ci-credential` (`publish-new` scope, matching `kla`'s bootstrap pattern). Verify `cargo info rust2-driver@0.1.0` and `cargo info rust2-ts@0.1.0` resolve and render their READMEs.
- **Lock down crates.io Trusted Publishing:**
  - Following the 2026-12-02 `rust2-std` decision ([std-trusted-publishing](/quest/m1/ffi-rs/std-trusted-publishing.md)), configure GitHub Actions Trusted Publishing (owner `kixel-ai`, repo `rust2`, the `rust2-release` workflow filename, environment `release`) and enable "Require trusted publishing for all new versions" on both `rust2-driver` and `rust2-ts` via Chrome so no long-lived token can publish subsequent versions.
- **Wire build-once `crabx` publishing with pre-publish smoke checks:**
  - Add `.github/workflows/binaries.yml` (via `crabx init`) wired to `crabx`'s candidate-archive reuse path ([kixel-ai/crabx#140](https://github.com/kixel-ai/crabx/issues/140)) so each release candidate builds once per target, runs a smoke translation on each platform before crates.io publication, and attests and uploads those exact verified archives once crates.io confirms visibility.
  - Verify `crabx rust2-ts --version` and a real smoke translation succeed on a clean non-Nix environment.
- **User-facing launch follow-up:**
  - File an issue on `kixel-ai/rust2` for the maintainer to try `crabx rust2-ts` end-to-end and promote the release.

## Waiting

- kixel-ai/crabx: [#140](https://github.com/kixel-ai/crabx/issues/140) lands so pre-publish candidate archives are smoke-tested and reused verbatim on publish without double-building across `crabx-dry-run.yml` and `binaries.yml`.

## Required

- [Cross-platform rust2-ts verification, Windows fixes, and crabx dry-run spike](/quest/m2/ts-release/cross-platform-spike.md) - proves all four platforms, Windows fixes, and `crabx` build compatibility before claiming permanent crates.io versions
- [Extend rust2-release for multi-workspace repos and migrate rust2's crates](/quest/m2/ts-release/release-multi-workspace.md) - provides the `rust2-release` workflow and Trusted Publishing target for `rust2-driver` and `rust2-ts`
