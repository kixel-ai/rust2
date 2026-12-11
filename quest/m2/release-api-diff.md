# [M] Embed cargo-semver-checks in-process and spike direct .rmeta/TyCtxt semver diffing

## Goal

Eliminate subprocess/IPC and redundant JSON-parsing overhead in `rust2-release`'s API compatibility checks by embedding `cargo-semver-checks` in-process over `vango-cache`-cached `rustdoc` JSON (staying on stable Rust with full ~150-lint parity), and then run a measured spike comparing that cached baseline against direct `.rmeta` / nightly `TyCtxt` public-API diffing before deciding whether to replace upstream `cargo-semver-checks`.

Non-goals: cutting `rust2-release` integration test CPU ahead of this work (owned by [release-and-package-test-cpu](/quest/m0/release-and-package-test-cpu.md)), dropping any existing semver safety lint without measured justification, or tying `rust2-release` to nightly `rustc_private` without spike evidence.

## Plan

`rust2-release` currently spawns `cargo doc --output-format=json` (twice per crate: baseline and current) and shells out to `cargo-semver-checks` per crate (`release/src/api.rs`, `release/src/rustdoc.rs`), paying full subprocess startup and deserializing large rustdoc JSON trees repeatedly. Because `rust2-release` runs on stable Rust and `cargo-semver-checks` encodes ~150 subtle Rust semver rules (sealed traits, `#[non_exhaustive]`, `Send`/`Sync` auto-trait leaks, re-export paths, const generics), replacing those lints blindly carries high correctness risk.

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Embed `cargo-semver-checks` in-process and serve `rustdoc` JSON through `vango-cache` first, then spike direct `.rmeta` / `TyCtxt` diffing against that measured floor before deciding whether to replace upstream semver lints (rejected: building a standalone nightly `rustc_private` `driver/semver` outright before measuring cached in-process `cargo-semver-checks` and auditing lint parity).

Implementation:
- **Phase 1: In-process `cargo-semver-checks` + cached `rustdoc` JSON (stable Rust):**
  - Replace `Command::new("cargo-semver-checks")` subprocess spawning in `release/src/api.rs` with the `cargo-semver-checks` Rust library API in-process, reusing parsed rustdoc indexes across both semver checking and `rust2-release`'s own exposed-API addition diff (`release/src/rustdoc.rs`) so each JSON file is parsed once instead of twice.
  - Verify `vango-shim` caches `rustdoc --output-format=json` cleanly across `rust2-release` runs on `moq` and `rust2`, eliminating redundant baseline/current `rustdoc` invocations.
  - Measure wall time, CPU-s, and peak RSS on `moq`'s full workspace release plan before and after Phase 1.
- **Phase 2: Measured `.rmeta` / `TyCtxt` diff spike:**
  - If Phase 1's remaining `rustdoc` + Trustfall cost is still material (>5s warm or >30s cold on `moq`), benchmark a lightweight prototype extracting public API signatures via `rustc_private` (`rust2-driver` / `rust2-ir`) or thin `.rmeta` inspection against Phase 1 on `moq`'s workspace, auditing lint coverage gaps vs `cargo-semver-checks`.
  - Record findings and either open a follow-up quest for a dedicated `rust2-api-diff` extractor or close this quest with Phase 1 as the durable architecture.

## Required

- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - enables caching `rustdoc --output-format=json` across runs

## Related

- [Cut rust2-release and package Python test CPU 8-10x](/quest/m0/release-and-package-test-cpu.md) - cuts `rust2-release` test CPU immediately in `m0`
- [Plan the workspace once per rust2-release run](/quest/m1/release-plan-once.md) - avoids repeating planning across release units
