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
- **Parallel `cargo-semver-checks` execution and fixed-point promotion:**
  - Run `cargo_semver_checks` (as a library crate, or via the `cargo-semver-checks` binary with `--baseline-rustdoc` and `--current-rustdoc`) in parallel across selected crates.
  - Any detected breaking lint promotes that crate to a breaking bump (minor on `0.x`, major on `>=1.0`), which feeds back into the planner's fixed-point solver: lifting its version group siblings to the new `MAJOR.MINOR.0` and triggering semver checks on any workspace library dependents not yet checked (catching transitive re-export breaks).
  - Record structured `cargo-semver-checks` lint titles, item paths, and spans in `plan --json` so downstream LLM `MIGRATE.md` generation receives exact API break facts.
- **External checker hook (`[workspace.metadata.release].check`):**
  - Run the configured command (if any) and parse a documented, strict JSON report (`[{ "package": "...", "bump": "none|patch|minor|major", "breaks": [...] }]`), failing loudly on nonzero exit or malformed JSON.
  - Merge reported bumps and break entries into the fixed-point plan and `plan --json`, letting `moq`'s `just api-diff` and `rust2-ffi --baseline` drive minor/major gating and `MIGRATE.md` context without coupling `rust2-release` to external toolchains.

Tests: fixture workspace tests covering (1) additive vs breaking public Rust API change detection, (2) breaking dependency whose type is re-exported by a dependent library (promotes dependent and its group to breaking) vs internal-only dependency break (dependent takes patch only), (3) private `_`-feature isolation, (4) baseline rustdoc cache reuse on repeated runs, (5) external checker JSON integration and malformed-output refusal, and (6) measured wall-time benchmark running `rust2-release plan` against `moq-dev/moq` compared to `release-plz` recorded in the PR.

## Required

- [Workspace change detection, shared-minor version groups, and deterministic plan](/quest/m1/release/planner.md) - provides the workspace graph, change detection, group solver, and JSON plan schema
