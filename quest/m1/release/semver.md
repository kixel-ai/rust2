# [M] Shared-build cargo-semver-checks and external API-diff hook

## Goal

Add fast, shared-build `cargo-semver-checks` analysis and a pluggable external checker hook to `rust2-release plan`, replacing `release-plz`'s slow per-crate temporary-directory rustdoc builds while catching breaking Rust API changes, re-exported breaking workspace dependency changes, and external non-Rust/FFI/CLI API breaks.

Non-goals: building language-specific parsers for TypeScript, Python, Swift, Kotlin, Go, or C++ inside `rust2-release` (repos plug those in via the external checker hook or `rust2-ffi --baseline`).

## Plan

Builds on [the deterministic planner](/quest/m1/release/planner.md) for [rust2-release](/quest/m1/release/README.md):

- **Skip unchanged crates first:** only run rustdoc and semver checks on publishable library crates that either have a packaged source change since their published baseline OR depend (directly or transitively) on a workspace crate taking a breaking bump (to catch re-exported type breaks). Binary-only and unpublished crates are skipped.
- **One shared rustdoc build per side (matching `moq`'s `sh/api-diff/run.sh` speedup):**
  - Generate current rustdoc JSON for all selected crates in a single workspace `cargo doc --locked --no-deps --all-features` invocation with `RUSTC_BOOTSTRAP=1` and `-Z unstable-options --output-format json`, reusing `CARGO_TARGET_DIR`.
  - Generate baseline rustdoc JSON in one synthetic baseline workspace (`Cargo.toml` pinning `=<published>` with matching published features) into a separate baseline target directory, caching each baseline `<lib>.json` keyed by `(crate, version, rustc_version, features)` so subsequent runs skip already-built baselines.
  - Isolate crates that define private `_`-prefixed features (on either current or baseline) into single-crate rustdoc invocations without those private features, so workspace feature unification cannot leak private items into the diff.
- **Parallel `cargo-semver-checks`, Cargo feature compatibility, and public-dependency type identity:**
  - Run `cargo_semver_checks` (as a library crate, or via `cargo-semver-checks` with `--baseline-rustdoc` and `--current-rustdoc`) in parallel across selected crates.
  - **Cargo feature metadata check:** `--all-features` rustdoc JSON alone does not see removed features or items dropped from `[features].default` (e.g. removing `client` from `moq-auth`'s default features). Supply Cargo package metadata for both baseline (from crates.io sparse-index `features`/`features2` and unpacked manifest) and current (`cargo metadata`) alongside the shared rustdoc JSON, and explicitly fail/promote to breaking whenever a public feature is removed, a feature is removed from `default`, or a public feature stops implying a previously implied feature or optional dependency.
  - **Public-dependency type identity check:** upgrading a dependency incompatibly (e.g. `moq-pattern` `0.1 -> 0.2`, `1.x -> 2.x`, or `0.0.x -> 0.0.y`) breaks callers of any crate whose public API exposes types or traits from that dependency (such as `moq-auth::Grant` exposing `moq_pattern::Patterns`), even when the type's shape and path are identical in rustdoc JSON. Walk each checked crate's baseline/current rustdoc JSON public items and re-exports to identify dependencies whose items appear in the crate's public API, and set a breaking version floor whenever any publicly exposed dependency (workspace or external) moves to a SemVer-incompatible version.
  - Any detected breaking lint, feature break, or public-dependency incompatibility promotes that crate to a breaking bump (minor on `0.x`, major on `>=1.0`), feeding back into the planner's fixed-point solver: lifting its version group siblings to the new `MAJOR.MINOR.0` and triggering checks on any workspace library dependents whose `VersionReq` or public API is affected.
  - Record structured `cargo-semver-checks` lint titles, feature/public-dep break diagnostics, item paths, and spans in `plan --json` so downstream LLM `MIGRATE.md` generation receives exact API break facts.
- **External checker hook (`[workspace.metadata.release].check`):**
  - Define a strict exit-0 JSON protocol: the external checker exits `0` for all normal analysis outcomes (including detected API breaks!) and writes `[{ "package": "...", "bump": "none|patch|minor|major", "breaks": [...] }]` to stdout, reserving nonzero exit codes strictly for checker/environment failures. Fail loudly on nonzero exit or malformed JSON.
  - Because existing checkers such as `moq`'s `just api-diff --deny` (Markdown + nonzero exit on break) and `rust2-ffi --baseline` (compiler errors + nonzero exit on break) exit nonzero on breaks, document and test a thin adapter / `--json` mode contract so detected breaks flow cleanly into `plan --json` and open a gated breaking Release PR instead of aborting the release workflow.

Tests: fixture workspace tests covering (1) additive vs breaking public Rust API change detection, (2) removing a feature from `[features].default` (such as `moq-auth`'s `client` feature) caught as a breaking change despite `--all-features` rustdoc builds, (3) incompatible upgrade of a publicly exposed dependency (`0.1 -> 0.2`) with identical type shapes caught as a breaking change on the dependent crate vs internal-only dependency upgrade (patch only), (4) private `_`-feature isolation, (5) baseline rustdoc cache reuse on repeated runs, (6) exit-0 external checker JSON adapter integration (including detected breaks opening a gated plan rather than aborting) and nonzero/malformed-output refusal, and (7) measured wall-time benchmark running `rust2-release plan` against `moq-dev/moq` compared to `release-plz` recorded in the PR.

## Required

- [Workspace change detection, shared-minor version groups, and deterministic plan](/quest/m1/release/planner.md) - provides the workspace graph, change detection, group solver, and JSON plan schema
