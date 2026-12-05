# [S] Bootstrap and ship prebuilt rust2-ts 0.1.0 via crates.io and crabx

## Goal

`rust2-driver` `0.1.0` and `rust2-ts` `0.1.0` are published on crates.io with Trusted Publishing enforced, `crabx` publishes attested prebuilt archives for Linux (`x86_64` and `aarch64` glibc), macOS (`arm64`), and Windows (`x86_64`) without repeating CI builds, and `crabx rust2-ts --out <dir>` works end-to-end on a clean non-Nix machine.

Non-goals: publishing `rust2-ffi`, `rust2-pub`, or `rust2-lean`, or publishing the `rs.ts` runtime to npm.

## Plan

Completes [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Land `binaries.yml` and verify candidate archives BEFORE uploading `0.1.0`:**
  - `crabx`'s normal discovery skips any crates.io version published before `.github/workflows/binaries.yml` was added. Add `.github/workflows/binaries.yml` (via `crabx init`, wired to [kixel-ai/crabx#140](https://github.com/kixel-ai/crabx/issues/140)'s candidate-archive reuse path) and land the publishable `0.1.0` manifests (`publish = true`, `rust2-driver = { version = "0.1.0", path = "../driver" }`) BEFORE uploading to crates.io.
  - Prepare the candidate archives on the exact release commit and require all four platform smoke checks (`x86_64`/`aarch64` Linux glibc, `arm64` macOS, `x86_64` Windows: unpacking the archive and running both `rust2-ts --version` and a real smoke translation via `rust2-ts-driver`) to pass before crates.io upload.
- **Bootstrap `0.1.0` on crates.io and attest/publish the prepared archives:**
  - Publish `rust2-driver` `0.1.0`, wait for sparse-index visibility, then publish `rust2-ts` `0.1.0` using Bitwarden Secrets Manager's `cargo-ci-credential` (`publish-new` scope, matching `kla`'s bootstrap pattern). Verify `cargo info rust2-driver@0.1.0` and `cargo info rust2-ts@0.1.0` resolve and render their READMEs.
  - Trigger `binaries.yml` to verify crates.io's recorded commit matches the prepared candidate, then attest and publish those exact pre-tested archive bytes without rebuilding.
  - Verify `crabx rust2-ts --version` and a real smoke translation succeed on a clean non-Nix environment.
- **Activate automated `stable` releases with per-release archive smoke gating and Trusted Publishing:**
  - Once `0.1.0` is visible on crates.io, add the unified nightly workspace to `rust2`'s live `rust2-release` workflow with `rust2-driver` and `rust2-ts` in a `[workspace.metadata.release.groups]` shared-minor group (so breaking shared CLI or nightly-bump changes lift both crates to `0.(MINOR+1).0`, while same-nightly `rust2-driver` fixes cascade a patch bump into `rust2-ts`).
  - Wire `crabx#140` candidate archive builds plus all four platform smoke checks into the pre-upload step for any verified batch containing `rust2-ts` (keyed by that batch's recorded release commit SHA and version, after the release commit exists and before the first registry upload), rather than into the workspace `pre-release` hook that [`rust2-release run`](/release/README.md#run) runs before a direct patch push and before each batch's upload (whose first run, from the branch checkout, would otherwise build the previous version first and rebuild for the bumped commit). Keep ordinary release checks (`quest check --release`) in both `pre-release` invocations, and attest and publish those exact checked archive bytes once crates.io confirms visibility.
  - Following the 2026-12-02 `rust2-std` decision (the finished `std-trusted-publishing` quest), configure GitHub Actions Trusted Publishing (owner `kixel-ai`, repo `rust2`, the `rust2-release` workflow filename, and the `stable`-authorized publishing environment configured in [release-multi-workspace](/quest/m2/ts-release/release-multi-workspace.md)) and enable "Require trusted publishing for all new versions" on both `rust2-driver` and `rust2-ts` via Chrome so no long-lived token can publish subsequent versions.
- **User-facing launch follow-up:**
  - File an issue on `kixel-ai/rust2` for the maintainer to try `crabx rust2-ts` end-to-end and promote the release.

## Waiting

- kixel-ai/crabx: [#140](https://github.com/kixel-ai/crabx/issues/140) lands so pre-publish candidate archives are smoke-tested and reused verbatim on publish without double-building across `crabx-dry-run.yml` and `binaries.yml`.

## Required

- [Cross-platform rust2-ts verification, Windows fixes, and crabx dry-run spike](/quest/m2/ts-release/cross-platform-spike.md) - proves all four platforms, Windows fixes, and `crabx` build compatibility before claiming permanent crates.io versions
- [Extend rust2-release for multi-workspace repos and migrate rust2's crates](/quest/m2/ts-release/release-multi-workspace.md) - provides the `rust2-release` workflow and Trusted Publishing target for `rust2-driver` and `rust2-ts`
