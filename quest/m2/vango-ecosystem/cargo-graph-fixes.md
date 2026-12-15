# [M] Fix verified Cargo manifest, feature, lint, and config bugs in vango-graph and vango

## Goal

Fix the verified Cargo compatibility bugs in `vango-graph` and `vango` that break real-world ecosystem workspaces (`tokio`, `quinn`, `hyper`, `bevy`), requiring a pinned Cargo differential reproduction for every compatibility change while preserving Cargo's documented behavior and loud errors for unsupported build semantics.

Non-goals: adding a `cargo --unit-graph` fallback, supporting resolver v1 (`serde`), supporting unstable `cargo-features` / `build-std` / artifact dependencies (`vango-shim` covers those workspaces), or altering behaviors where `vango` already matches Cargo (host-platform `build-dependencies`, `$CARGO_HOME/..` config path base, empty `target.<triple>.rustflags = []` fallback, and Cargo's qualified lint forwarding).

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit, corrected after `/quest-review` and `/quest-advice`): ✅ fix `vango-graph`'s verified Cargo bugs directly against pinned Cargo differential tests without adding a `cargo --unit-graph` fallback (rejected: maintaining a dual `cargo --unit-graph` ingestion path; changing host-platform `build-dependencies`, `$CARGO_HOME/..` config roots, empty target rustflag fallback, or Cargo-matched lint forwarding).

- **Feature resolution fixes (`vango/src/feature.rs`):**
  - Respect `dep:` optional dependency hiding (`feature.rs:229-249`) so `-F foo` cannot bypass `dep:foo` and emit `--cfg feature="foo"`.
  - Enable implicit features for target-gated optional `dep/feat` entries even when `applicable()` is empty on the current target (`feature.rs:200-218`).
  - Skip resolving `[build-dependencies]` for packages with no build script (matching `vango-graph/src/lint/pins.rs:167`), while preserving host-platform evaluation of `[target.<cfg>.build-dependencies]` (`feature.rs:180`, matching Cargo's `platform_activated`).
- **Config, manifest & git discovery fixes (`vango-graph/src/{config,manifest,source,workspace}.rs`, `vango/src/config.rs`):**
  - Treat explicit empty `RUSTFLAGS=""` as clearing config rustflags (preserving Cargo's `CARGO_BUILD_RUSTFLAGS=""` merge behavior where configured `build.rustflags` remain, Cargo's fallback from empty `target.<triple>.rustflags = []` to `build.rustflags` at `vango/src/config.rs:344`, and Cargo's `Definition::root` parent-of-parent config base at `vango-graph/src/config.rs:46`).
  - Allow `CARGO_TARGET_TMPDIR` and `CARGO_TARGET_APPLIES_TO_HOST` instead of crashing on unknown `CARGO_TARGET_*` variables (`vango/src/config.rs:233-247`), prioritize exact triple over `cfg` in `linker()` (matching `runner()`), and accept `[build] rustc-workspace-wrapper = "clippy-driver"` in config.
  - Validate `[lints] workspace = true` cannot combine with extra tables (`workspace.rs:763-775`), reject non-integer lint `priority` values instead of silently defaulting to `0`, reject invalid extra keys alongside `workspace = true` in `DetailedDep`, validate `package.links` uniqueness, and walk git submodules (`source.rs:508-518`) plus symlinked inferred target directories (`manifest.rs:1097`).
  - Only relax `#[serde(deny_unknown_fields)]` to warnings for specific non-semantic manifest/profile keys where a pinned Cargo differential test proves Cargo warns; keep hard errors for any unknown setting that changes build semantics.
- **Verify:** require a pinned Cargo differential test comparing `vango metadata`, `vango units`, and `vango check` against Cargo for every fix above, and verify `tokio` and `quinn` manifests load cleanly.
