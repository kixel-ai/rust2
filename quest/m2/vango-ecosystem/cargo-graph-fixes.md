# [M] Fix Cargo manifest, feature, lint, and config bugs in vango-graph and vango

## Goal

Fix the concrete Cargo compatibility bugs in `vango-graph` and `vango` that currently break real-world ecosystem workspaces (`tokio`, `quinn`, `hyper`, `bevy`), verified by differential tests against Cargo on synthetic fixtures and pinned external manifests.

Non-goals: adding a `cargo --unit-graph` fallback, supporting resolver v1 (`serde`), or supporting unstable `cargo-features` / `build-std` / artifact dependencies (`vango-shim` covers those workspaces).

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ fix `vango-graph`'s concrete Cargo bugs directly without adding a `cargo --unit-graph` fallback (rejected: maintaining a dual `cargo --unit-graph` ingestion path).

- **`[lints]` routing & validation (`vango-graph/src/workspace.rs`, `vango/src/rustc.rs`):**
  - Route `[lints.rustdoc]` flags only to `rustdoc` (never `rustc`, which fails under `-D warnings` on `tokio`, `quinn`, `hyper`, and `bevy`) and `[lints.clippy]` flags only to `clippy-driver` (never `rustdoc --test`).
  - Reject `[lints] workspace = true` combined with extra tables (`workspace.rs:763-775`) and reject non-integer `priority` values instead of silently defaulting to `0`.
- **Feature resolution bugs (`vango/src/feature.rs`):**
  - Respect `dep:` optional dependency hiding (`feature.rs:229-249`) so `-F foo` cannot bypass `dep:foo` and emit `--cfg feature="foo"`.
  - Enable implicit features for target-gated optional `dep/feat` entries even when `applicable()` is empty on the current target (`feature.rs:200-218`).
  - Evaluate `[target.<cfg>.build-dependencies]` against the **target** triple while compiling the dep for `For::Host` (`feature.rs:168-191`), and skip resolving `[build-dependencies]` for packages without a build script.
- **Config, manifest & git discovery fixes (`vango-graph/src/{config,manifest,source}.rs`, `vango/src/config.rs`):**
  - Resolve relative paths in `$CARGO_HOME/config.toml` against `$CARGO_HOME`, not `$CARGO_HOME/..` (`vango-graph/src/config.rs:46`).
  - Allow `CARGO_TARGET_TMPDIR` and `CARGO_TARGET_APPLIES_TO_HOST` instead of crashing on unknown `CARGO_TARGET_*` variables (`vango/src/config.rs:233-247`), honor empty `RUSTFLAGS=""` / `target.<triple>.rustflags = []` clearing config rustflags, prioritize exact triple over `cfg` in `linker()` (matching `runner()`), and accept `[build] rustc-workspace-wrapper = "clippy-driver"` in config.
  - Warn instead of hard-erroring on unknown newer Cargo manifest/profile keys where Cargo warns (replacing blanket `#[serde(deny_unknown_fields)]` where appropriate), reject invalid extra keys alongside `workspace = true` in `DetailedDep`, validate `package.links` uniqueness, and walk git submodules (`source.rs:508-518`) plus symlinked inferred target directories (`manifest.rs:1097`).
- **Verify:** add differential tests comparing `vango metadata`, `vango units`, and `vango check` against Cargo for every bug above.
