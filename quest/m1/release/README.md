# [S] rust2-release: bump every crate moq releases

## Goal

`rust2-release bump`, and so `run`, packages and verifies every crate `moq-dev/moq` releases, so `rust2-release` can replace `release-plz` there. Today a release that bumps `moq-net` (or any other crate `libmoq` depends on) fails in `bump`: `libmoq`'s `build.rs` runs cbindgen, whose own `cargo metadata` on the unpacked package does not see Cargo's local overlay of unpublished siblings ([#1395](https://github.com/kixel-ai/rust2/issues/1395)).

Done when `rust2-release run --dry-run --json` on `moq`'s `release` branch with a probe patch to `moq-net` plans, bumps, and verifies every affected crate, and a test in `release/tests/release.rs` covers a build script that resolves an unpublished sibling.
`bump` must keep its guarantee that what it uploads builds from the packaged sources.

Non-goals: the `moq` cutover itself ([moq-dev/moq#10400](https://github.com/moq-dev/moq/issues/10400)) and multi-workspace support ([release-multi-workspace](/quest/m2/ts-release/release-multi-workspace.md)).

## Plan

`plan`, `bump`, `publish`, and `run` have landed; [release/README.md](/release/README.md) documents them, and this file's git history holds the design decided 2026-12-02 in `/quest-plan`.
A leaf patch (`moq-relay`) already dry-runs cleanly through `run` on `moq`'s `release` branch.

Decided 2026-12-05 (agent, maintainer-authorized in `/quest-start`): ✅ `bump` packages and verifies each crate in dependency order against a staged directory source replacing the registry, named by `<target-dir>/package/.cargo/config.toml` so a build script's own Cargo reads it too (rejected: skipping verification for such crates and verifying after upload, which drops `bump`'s guarantee that what uploads builds from the packaged sources).

Implemented with a test in [PR #1421](https://github.com/kixel-ai/rust2/pull/1421); what remains is the done check on Linux in moq's dev shell, `rust2-release run --dry-run --json` on `moq`'s `release` branch with a probe patch to `moq-net`. On Windows, `bump` on that probe packages and verifies every planned crate, libmoq included, once `moq-gst` (GStreamer) is set unpublished.

## Closes

- [#1395](https://github.com/kixel-ai/rust2/issues/1395)

## Related

- [Catch binding signature breaks and exhaustive enum additions in the FFI baseline](/quest/m1/ffi-baseline-signatures.md) - per-language `rust2-ffi` breaking-change detection that plugs in via the external checker hook
- [Extend rust2-release for multi-workspace repos and migrate rust2's crates](/quest/m2/ts-release/release-multi-workspace.md) - adds `--manifest-path` support so `rust2` dogfoods `rust2-release`
- [Publish every bump directly, and plan an unmerged promotion](/quest/m1/release-direct-publish.md) - drops `run`'s gated Release PR for Kixel Quest's shared contract
