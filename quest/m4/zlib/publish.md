# [M] Build, freeze, and publish the zlib crate and its WASM artifact

## Goal

`just cut`, `just ci`'s release freeze, and `.github/workflows/std.yml` (or `rust2-release`
once multi-workspace publishing lands) preview, freeze (including `web/zlib/wasm/Cargo.lock`),
reproducibly build, and publish the zlib crate (`rust2-zlib` or `rust2-web`, per the epic
pick) and its `zlib-rs` WASM artifact on `release` with trusted publishing and no compiled
binaries in git.

## Plan

Implements the release, versioning, and freeze contract of
[the zlib epic](/quest/m4/zlib/README.md) according to the maintainer's picks:

- **Version preview and freeze:**
  - Add the crate (`rust2-zlib`, or `rust2-web` if placed as a module) and the
    `web/zlib/wasm/` source package to `sh/cut.py`'s `CRATES` with unit coverage in
    `sh/cut.test.py`, so `just cut --dry-run` previews every version change before
    promotion.
  - Add `web/zlib` and `web/zlib/wasm` to `sh/frozen.py` checks in `just ci`
    (`sh/dispatch.sh`). Because `sh/frozen.py` currently puts `Cargo.lock` in `GENERATED`
    and skips it, explicitly extend the freeze check (e.g. an opt-in lockfile flag on
    `sh/frozen.py` or a companion lockfile check in `just ci`) so `web/zlib/wasm/Cargo.lock`
    — which pins `zlib-rs` — is compared byte-for-byte against `origin/release` alongside
    the packaged source, preventing a silent `zlib-rs` bump under an unchanged version.
- **Reproducible WASM build and trusted publishing on `release`:**
  - Keep the WASM build job separate from the publishing job that holds the `release`
    environment OIDC identity (matching `std.yml`'s `web`/`npm` split so no build script
    or proc macro can mint credentials), and verify the packaged artifact hash/version
    before publishing.
  - If **embedded into `rust2-zlib`** (recommended): the build job compiles
    `web/zlib/wasm/` for `wasm32-unknown-unknown`, encodes the `.wasm` into
    `web/zlib/src/web/zlib.wasm.b64`, packs `rust2-zlib`'s `.crate` tarball (verifying
    it includes `src/web/zlib.wasm.b64`), and uploads the tarball artifact; the publish
    job publishes that single crate to crates.io with trusted publishing. No second crate,
    no second trusted publisher, and no crates.io index-propagation wait.
  - If **external npm asset** (`@rust2/zlib-wasm`): the build job compiles
    `rust2_zlib.wasm`, packs the minimal `@rust2/zlib-wasm` tarball (no `rust2-ffi`, no
    `@rust2/std`), and uploads it; the publish job publishes `@rust2/zlib-wasm` to npm
    with `--provenance --access public` and publishes `rust2-zlib` to crates.io.
  - Coordinate with [release-multi-workspace](/quest/m2/release-multi-workspace.md) so the
    crate publishing job hands off cleanly once `rust2-release` takes over crates.io
    publishes (keeping the pre-package WASM build hook intact).
- **Trusted publisher bootstrap:** add a follow-up `Maintainer (action):` step only for
  initial crates.io (and npm, if external load is picked) trusted-publisher registration
  under `std.yml` + `release` environment if not already registered.

## Required

- [Crate and differential harness](/quest/m4/zlib/crate.md) - the crate and `web/zlib/wasm/` source to freeze and publish

## Related

- [Verify the first release cut](/quest/m3/verify-first-release-cut.md) - owns the `release` branch cut freeze and trusted-publisher verification
- [Multi-workspace rust2-release](/quest/m2/release-multi-workspace.md) - future crate publishing cutover
