# [S] Embed cargo-semver-checks in-process in rust2-release

## Goal

Eliminate `cargo-semver-checks` subprocess startup overhead in `rust2-release` by embedding upstream `cargo-semver-checks` in-process over `vango-cache`-cached `rustdoc` JSON (staying on stable Rust, unforked, with full ~150-lint parity).

Non-goals: forking `cargo-semver-checks` (ruled out in [semver-checks-watch](/quest/m3/semver-checks-watch.md)), dropping any existing semver safety lint, or building a direct `.rmeta` / nightly `TyCtxt` semver differ (dropped 2026-12-10).

## Plan

`rust2-release` already runs one shared `cargo doc --output-format=json` per side with checksum-cached baselines (`release/src/api.rs:53-54,94-108`, `release/src/rustdoc.rs:1-2,120`) and parses each JSON once for its own public-API addition diff (`release/src/surface.rs`, `release/src/api.rs:146-149`), then spawns a `cargo-semver-checks` subprocess per crate (`release/src/api.rs:249-267`), which parses the rustdoc JSON again inside Trustfall. Because `rust2-release` runs on stable Rust and `cargo-semver-checks` encodes ~150 subtle Rust semver rules (sealed traits, `#[non_exhaustive]`, `Send`/`Sync` auto-trait leaks, re-export paths, const generics), replacing those lints carries high correctness risk.

Decided 2026-12-10 (maintainer `/quest-plan` portfolio audit):
- ✅ Keep only in-process unforked `cargo-semver-checks` over `vango-cache`-cached `rustdoc` JSON and drop the Phase 2 direct `.rmeta` / `TyCtxt` semver-diff spike so `rust2-release` stays a lean stable-Rust releaser (rejected: keeping the `.rmeta`/`TyCtxt` spike; deleting this quest outright; forking `cargo-semver-checks`).

Implementation:
- Replace `Command::new("cargo-semver-checks")` subprocess spawning in `release/src/api.rs` with the unforked `cargo-semver-checks` crate API in-process.
- Check whether upstream `cargo-semver-checks`'s public API allows reusing a parsed `rustdoc_types::Crate` or Trustfall adapter with `release/src/surface.rs` without forking; if it only accepts file paths, record the remaining parse cost rather than forking.
- Verify `vango-shim` caches `rustdoc --output-format=json` cleanly across `rust2-release` runs on `moq` and `rust2`, eliminating redundant cold `rustdoc` builds across worktrees and CI.
- Measure wall time, CPU-s, and peak RSS on `moq`'s full workspace release plan before and after.

## Required

- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - enables caching `rustdoc --output-format=json` across runs

## Related

- [Watch upstream cargo-semver-checks for new minor and additive lints](/quest/m3/semver-checks-watch.md) - tracks upstream unforked `cargo-semver-checks` parity
