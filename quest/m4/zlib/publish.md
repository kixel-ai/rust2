# [M] Build, freeze, and publish rust2-zlib and its WASM artifact

## Goal

`just cut`, `just ci`'s release freeze, and `.github/workflows/std.yml` (or `rust2-release`
once multi-workspace publishing lands) preview, freeze, reproducibly build, and publish
`rust2-zlib` and its `zlib-rs` WASM artifact on `release` with trusted publishing and no
compiled binaries in git.

## Plan

Implements the release, versioning, and freeze contract of
[the zlib epic](/quest/m4/zlib/README.md) according to the maintainer's WASM delivery
pick:

- **Version preview and freeze:**
  - Add `rust2-zlib` (and the `web/zlib/wasm/` source crate) to `sh/cut.py`'s `CRATES`
    with unit coverage in `sh/cut.test.py`, so `just cut --dry-run` previews every version
    change before promotion.
  - Add `web/zlib` and `web/zlib/wasm` to `sh/frozen.py` checks in `just ci` (`sh/dispatch.sh`)
    so neither the Rust API nor the pinned `zlib-rs` WASM source can change under a
    version `origin/release` already holds.
- **Reproducible WASM build and trusted publishing on `release`:**
  - Keep the WASM build job separate from the publishing job that holds the `release`
    environment OIDC identity (matching `std.yml`'s `web`/`npm` split so no build script
    or proc macro can mint credentials), and verify the artifact hash/version before
    publishing.
  - If **embedded companion crate** (`rust2-zlib-wasm` on crates.io, recommended): build
    `web/zlib/wasm` for `wasm32-unknown-unknown`, generate `rust2-zlib-wasm` containing
    the base64 `&'static str` constant, `ABI_VERSION`, and `ZLIB_RS_VERSION`, publish
    `rust2-zlib-wasm` at the exact version `rust2-zlib` pins (`=X.Y.Z`), then publish
    `rust2-zlib` once crates.io serves `rust2-zlib-wasm`.
  - If **external npm asset** (`@rust2/zlib-wasm`): build `rust2_zlib.wasm`, pack the
    minimal `@rust2/zlib-wasm` tarball (no `rust2-ffi`, no `@rust2/std`), publish it to
    npm with `--provenance --access public`, and publish `rust2-zlib` to crates.io.
  - Coordinate with [release-multi-workspace](/quest/m2/release-multi-workspace.md) so the
    crate publishing job hands off cleanly once `rust2-release` takes over crates.io
    publishes.
- **Trusted publisher bootstrap:** add a follow-up `Maintainer (action):` step only for
  initial crates.io / npm trusted-publisher registration (which requires web UI setup on
  the registry) if not already registered under `std.yml` + `release` environment.

## Required

- [Crate and differential harness](/quest/m4/zlib/crate.md) - the crate and `web/zlib/wasm/` source to freeze and publish

## Related

- [Verify the first release cut](/quest/m3/verify-first-release-cut.md) - owns the `release` branch cut freeze and trusted-publisher verification
- [Multi-workspace rust2-release](/quest/m2/release-multi-workspace.md) - future crate publishing cutover
