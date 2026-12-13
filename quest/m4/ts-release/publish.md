# [S] Bootstrap and ship prebuilt rust2-ts 0.1.0 via crates.io and crabx

## Goal

`rust2-driver-launch` `0.1.0`, `rust2-driver` `0.1.0`, and `rust2-ts` `0.1.0` are published on crates.io with Trusted Publishing enforced, `crabx` publishes attested prebuilt archives (built after publish) for Linux (`x86_64` and `aarch64` glibc), macOS (`arm64`), and Windows (`x86_64`), and `crabx rust2-ts --out <dir>` works end-to-end on a clean non-Nix machine.

Non-goals: publishing `rust2-ffi` or publishing the `rs.ts` runtime to npm.

## Plan

Completes [prebuilt rust2-ts releases](/quest/m4/ts-release/README.md) (decided 2026-12-03):

- **Land `binaries.yml` and the publishable manifests BEFORE uploading `0.1.0`:**
  - `crabx`'s `discover()` skips any crates.io version published before `.github/workflows/binaries.yml` was added, so add the standard caller via `crabx init` and land the publishable `0.1.0` manifests (`publish = true`; in `rust2-ts`, `rust2-driver = { version = "0.1.0", path = "../driver" }` and `rust2-driver-launch = { version = "0.1.0", path = "../driver/launch" }`; in `rust2-driver`, only `rust2-driver-launch = { version = "0.1.0", path = "launch" }`) first. Use `crabx` as is, with no candidate archives or config ([kixel-ai/crabx#140](https://github.com/kixel-ai/crabx/issues/140) was closed as won't fix).
- **Bootstrap `0.1.0` on crates.io and let `crabx` build the archives after publish:**
  - Publish `rust2-driver-launch` `0.1.0`, then `rust2-driver` `0.1.0`, waiting for sparse-index visibility after each, then publish `rust2-ts` `0.1.0` using Bitwarden Secrets Manager's `cargo-ci-credential` (`publish-new` scope, matching `kla`'s bootstrap pattern). Verify `cargo info` resolves `rust2-driver-launch@0.1.0`, `rust2-driver@0.1.0`, and `rust2-ts@0.1.0` and render their READMEs.
  - `crabx` then builds, attests, and publishes the archives (`binaries.yml` picks `0.1.0` up). A failed required target fails the run and holds back all of that version's archives, so users compile from crates.io (which needs the nightly pinned in `rust-toolchain.toml` with `rustc-dev`, which only building the driver needs: running it needs `rust-src` alone); a red run is a bug to fix, not a trust failure.
  - Verify the archives on all four platforms (`x86_64`/`aarch64` Linux glibc, `arm64` macOS, `x86_64` Windows): unpack the published archive, run `rust2-ts --version`, and run a real smoke translation via `rust2-ts-driver`. Then verify `crabx rust2-ts --version` and a real smoke translation on a clean non-Nix environment. The [cross-platform spike](/quest/m4/ts-release/cross-platform-spike.md) proves the same checks on a dry-run build before the permanent upload.
- **Activate automated `release`-branch releases with Trusted Publishing:**
  - Once `0.1.0` is visible on crates.io, add the unified nightly workspace to `rust2`'s live `rust2-release` workflow (a second `run --manifest-path nightly/Cargo.toml` step in `release.yml`, and the same `verify` step beside the root workspace's in `queue-build.yml`, each running every cargo command on `nightly/rust-toolchain.toml`'s toolchain: `rust2-release` runs the caller's cargo (`CARGO`, which `cargo run` sets, else `PATH`'s), so either it selects the workspace's own toolchain itself, per PR [#1734](https://github.com/kixel-ai/rust2/pull/1734)'s `## Waiting`, or these steps run it with the nightly's cargo and without `CARGO`/`RUSTUP_TOOLCHAIN`, as `xtask/src/toolchain.rs`'s `command` does) with `rust2-driver-launch`, `rust2-driver`, and `rust2-ts` in a `[workspace.metadata.release.groups]` shared-minor group (so breaking shared CLI or nightly-bump changes, which rewrite the launcher's pinned `CHANNEL`, lift all three crates to `0.(MINOR+1).0`, while same-nightly `rust2-driver-launch` or `rust2-driver` fixes cascade a patch bump into their dependents). Run ordinary release checks (`quest check --release`) and `rust2-release verify` in the `release` branch's merge queue (since [`rust2-release run`](/release/README.md#run) drops `pre-release` and runs every release bump as a PR through the queue); `crabx` builds each later release's archives after publish.
  - Following the 2026-12-02 `rust2-std` decision (the finished `std-trusted-publishing` quest), configure GitHub Actions Trusted Publishing (owner `kixel-ai`, repo `rust2`, the `rust2-release` workflow filename, and the `release`-authorized publishing environment `.github/workflows/release.yml` runs in) and enable "Require trusted publishing for all new versions" on `rust2-driver-launch`, `rust2-driver`, and `rust2-ts` via Chrome so no long-lived token can publish subsequent versions.
- **User-facing launch follow-up:**
  - File an issue on `kixel-ai/rust2` for the maintainer to try `crabx rust2-ts` end-to-end and promote the release.

## Required

- [Cross-platform rust2-ts verification, Windows launcher, and crabx dry-run spike](/quest/m4/ts-release/cross-platform-spike.md) - proves all four platforms, the Windows launcher, and `crabx` build compatibility before claiming permanent crates.io versions
