# [M] Build, freeze, and publish the zlib crate and its WASM artifact

## Goal

`just cut`, `just ci`'s release freeze, and `.github/workflows/std.yml` (or `rust2-release`
once multi-workspace publishing lands) preview, freeze (including `web/zlib/wasm/Cargo.lock`),
reproducibly build, and publish `rust2-zlib` and its embedded `zlib-rs` WASM artifact on
`release` with trusted publishing and no compiled binaries in git.

## Plan

Implements the release, versioning, and freeze contract of
[the zlib epic](/quest/m4/zlib/README.md):

- **Version preview and freeze:**
  - Add `rust2-zlib` and the `web/zlib/wasm/` source package to `xtask/src/cut.rs` with coverage in
    `xtask/tests/cut.rs`, so `just cut --dry-run` previews every version change before
    promotion.
  - Add `web/zlib` and `web/zlib/wasm` to `rust2-pack-std crate` checks in `just ci`
    (`sh/dispatch.sh`). Because `rust2-pack-std crate` currently puts `Cargo.lock` in `GENERATED`
    and skips it, explicitly extend the freeze check (e.g. an opt-in lockfile flag on
    `rust2-pack-std crate` or a companion lockfile check in `just ci`) so `web/zlib/wasm/Cargo.lock`
    — which pins `zlib-rs` — is compared byte-for-byte against `origin/release` alongside
    the packaged source, preventing a silent `zlib-rs` bump under an unchanged version.
- **Reproducible WASM build and trusted publishing on `release`:**
  - Keep the WASM build job separate from the publishing job that holds the `release`
    environment OIDC identity (matching `std.yml`'s `web`/`npm` split so no build script
    or proc macro can mint credentials), and verify the packaged artifact hash/version
    before publishing.
  - The build job compiles
    `web/zlib/wasm/` for `wasm32-unknown-unknown`, encodes the `.wasm` into
    `web/zlib/src/web/zlib.wasm.b64`, packs `rust2-zlib`'s `.crate` tarball (verifying
    it includes `src/web/zlib.wasm.b64`, which `web/zlib/Cargo.toml` lists in
    `package.include` because Cargo drops git-ignored files otherwise), and uploads the tarball artifact; the publish
    job publishes that single crate to crates.io with trusted publishing. No second crate,
    no second trusted publisher, and no crates.io index-propagation wait.
  - Coordinate with [the first release cut](/quest/m3/verify-first-release-cut.md) so the
    crate publishing job hands off cleanly once `rust2-release` takes over crates.io
    publishes (keeping the pre-package WASM build hook intact).
- **Trusted publisher bootstrap:** add a follow-up `Maintainer (action):` step only for
  initial crates.io trusted-publisher registration
  under `std.yml` + `release` environment if not already registered.

## Required

- [Crate and differential harness](/quest/m4/zlib/crate.md) - the crate and `web/zlib/wasm/` source to freeze and publish

## Related

- [Verify the first release cut](/quest/m3/verify-first-release-cut.md) - owns the `release` branch cut freeze and trusted-publisher verification
- [Multi-workspace rust2-release](/release/README.md#several-workspaces) - per-workspace release commands
