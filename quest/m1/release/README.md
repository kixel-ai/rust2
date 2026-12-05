# [S] rust2-release: bump every crate moq releases

## Goal

`rust2-release bump`, and so `run`, packages and verifies every crate `moq-dev/moq` releases, so `rust2-release` can replace `release-plz` there. Today a release that bumps `moq-net` (or any other crate `libmoq` depends on) fails in `bump`: `libmoq`'s `build.rs` runs cbindgen, whose own `cargo metadata` on the unpacked package does not see Cargo's local overlay of unpublished siblings ([#1395](https://github.com/kixel-ai/rust2/issues/1395)).

Done when `rust2-release run --dry-run --json` on `moq`'s `release` branch with a probe patch to `moq-net` plans, bumps, and verifies every affected crate, and a test in `release/tests/release.rs` covers a build script that resolves an unpublished sibling.
`bump` must keep its guarantee that what it uploads builds from the packaged sources.

Non-goals: the `moq` cutover itself ([moq-dev/moq#10400](https://github.com/moq-dev/moq/issues/10400)) and multi-workspace support ([release-multi-workspace](/quest/m2/ts-release/release-multi-workspace.md)).

## Plan

`plan`, `bump`, `publish`, and `run` have landed; [release/README.md](/release/README.md) documents them, and this file's git history holds the design decided 2026-12-02 in `/quest-plan`.
A leaf patch (`moq-relay`) already dry-runs cleanly through `run` on `moq`'s `release` branch.

Candidate directions from #1395, to settle with the maintainer before building:

- Verify each packaged crate in dependency order against a local registry holding its already-packaged siblings, so a nested `cargo metadata` resolves them too.
- Skip verification only for crates whose build scripts need it, and verify them after upload instead.

## Closes

- [#1395](https://github.com/kixel-ai/rust2/issues/1395)

## Related

- [Catch binding signature breaks and exhaustive enum additions in the FFI baseline](/quest/m1/ffi-baseline-signatures.md) - per-language `rust2-ffi` breaking-change detection that plugs in via the external checker hook
- [Extend rust2-release for multi-workspace repos and migrate rust2's crates](/quest/m2/ts-release/release-multi-workspace.md) - adds `--manifest-path` support so `rust2` dogfoods `rust2-release`
- [Publish every bump directly, and plan an unmerged promotion](/quest/m1/release-direct-publish.md) - drops `run`'s gated Release PR for Kixel Quest's shared contract
