# [M] Embed cargo-semver-checks in-process and spike direct .rmeta/TyCtxt semver diffing

## Goal

Eliminate `cargo-semver-checks` subprocess startup overhead in `rust2-release` by embedding upstream `cargo-semver-checks` in-process over `vango-cache`-cached `rustdoc` JSON (staying on stable Rust, unforked, with full ~150-lint parity), and then run a measured spike comparing that cached baseline against direct `.rmeta` / nightly `TyCtxt` public-API diffing before deciding whether to replace upstream `cargo-semver-checks`.

Non-goals: cutting `rust2-release` integration test CPU ahead of this work (owned by [release-and-package-test-cpu](/quest/m0/release-and-package-test-cpu.md)), forking `cargo-semver-checks` (ruled out in [semver-checks-watch](/quest/m3/semver-checks-watch.md)), dropping any existing semver safety lint without measured justification, or tying `rust2-release` to nightly `rustc_private` without spike evidence.

## Plan

`rust2-release` already runs one shared `cargo doc --output-format=json` per side with checksum-cached baselines (`release/src/api.rs:53-54,90-104`, `release/src/rustdoc.rs:1-2,120`) and parses each JSON once for its own public-API addition diff (`release/src/surface.rs`, `release/src/api.rs:142-145`), then spawns a `cargo-semver-checks` subprocess per crate (`release/src/api.rs:212-230`), which parses the rustdoc JSON again inside Trustfall. Because `rust2-release` runs on stable Rust and `cargo-semver-checks` encodes ~150 subtle Rust semver rules (sealed traits, `#[non_exhaustive]`, `Send`/`Sync` auto-trait leaks, re-export paths, const generics), replacing those lints blindly carries high correctness risk.

Decided 2026-12-10 (maintainer `/quest-plan`, baseline corrected in PR review):
- ✅ Embed unforked `cargo-semver-checks` in-process and serve `rustdoc` JSON through `vango-cache` first, check whether upstream's library API allows sharing parsed rustdoc data without forking, and then spike direct `.rmeta` / `TyCtxt` diffing against that measured floor before deciding whether to replace upstream semver lints (rejected: building a standalone nightly `rustc_private` `driver/semver` outright before measuring cached in-process `cargo-semver-checks` and auditing lint parity; forking `cargo-semver-checks`).

Implementation:
- **Phase 1: In-process `cargo-semver-checks` + cached `rustdoc` JSON (stable Rust, unforked):**
  - Replace `Command::new("cargo-semver-checks")` subprocess spawning in `release/src/api.rs` with the unforked `cargo-semver-checks` crate API in-process.
  - Investigate whether upstream `cargo-semver-checks`'s public API allows reusing a parsed `rustdoc_types::Crate` or Trustfall adapter with `release/src/surface.rs` without forking; if it only accepts file paths, record the remaining parse cost rather than forking.
  - Verify `vango-shim` caches `rustdoc --output-format=json` cleanly across `rust2-release` runs on `moq` and `rust2`, eliminating redundant cold `rustdoc` builds across worktrees and CI.
  - Measure wall time, CPU-s, and peak RSS on `moq`'s full workspace release plan before and after Phase 1.
- **Phase 2: Measured `.rmeta` / `TyCtxt` diff spike:**
  - If Phase 1's remaining `rustdoc` + Trustfall cost is still material (>5s warm or >30s cold on `moq`), benchmark a lightweight prototype extracting public API signatures via `rustc_private` (`rust2-driver` / `rust2-ir`) or thin `.rmeta` inspection against Phase 1 on `moq`'s workspace, auditing lint coverage gaps vs `cargo-semver-checks`.
  - Record findings and either open a follow-up quest for a dedicated `rust2-api-diff` extractor or close this quest with Phase 1 as the durable architecture.

## Required

- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - enables caching `rustdoc --output-format=json` across runs

## Related

- [Cut rust2-release and package Python test CPU 8-10x](/quest/m0/release-and-package-test-cpu.md) - cuts `rust2-release` test CPU immediately in `m0`
- [Plan the workspace once per rust2-release run](/quest/m1/release-plan-once.md) - avoids repeating planning across release units
- [Watch upstream cargo-semver-checks for new minor and additive lints](/quest/m3/semver-checks-watch.md) - tracks upstream unforked `cargo-semver-checks` parity
