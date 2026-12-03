# [M] Workspace change detection, shared-minor version groups, and deterministic plan

## Goal

Add the `release/` standalone Cargo workspace (`rust2-release` binary, exported as `packages.release` in `flake.nix` and wired into `justfile` and `sh/dispatch.sh`) implementing `rust2-release plan [--json]`, which deterministically computes each publishable crate's next version from git history, crates.io sparse-index state, packaged source diffs, shared-minor/independent-patch groups, artifact-crate cascades, and conventional-commit breaking floors.

Non-goals: running `cargo-semver-checks` or external checkers, mutating manifests, or publishing to crates.io.

## Plan

Implements the core planner for [rust2-release](/quest/m1/release/README.md) with all decisions recorded on 2026-12-02:

- **Workspace layout:** standalone `[workspace]` under `release/` (like `kla/`), wired into `flake.nix` (`packages.release`), `justfile`, and `sh/dispatch.sh` under a distinct module name (such as `rust2-release`, avoiding collision with `sh/dispatch.sh`'s existing `release` module for `ffi/release/`, or renaming that module to `ffi-release`) so `just ci` checks and tests it on edits to `release/`.
- **Configless default + `[workspace.metadata.release]`:**
  - Discover publishable crates via `cargo metadata --locked --no-deps` (`publish != []`), requiring zero config when a repo has no version groups or hooks.
  - Parse optional `[workspace.metadata.release]` in the root `Cargo.toml`:
    - `groups`: named sets of crates sharing one `MAJOR.MINOR` with independent `PATCH` (e.g. `moq`, `kuic` = `["kuic", "kuic-sock", "kongest"]`, `kio` = `["kio", "kio-macros"]`). Reject unknown crate names, duplicate membership across groups, unpublished members, or mismatched current `MAJOR.MINOR` within a group with a clear error.
    - `post-bump`: optional command list (e.g. `["just", "rs", "cargo-nix"]`) validated as syntax here and executed by the bumper.
    - `pre-release`: optional gate command list (e.g. `["quest", "check", "--release"]`) executed before pushing a direct patch bump and before publishing.
    - `check`: optional external checker command list (exit-0 JSON contract defined for the semver quest).
  - Never accept unknown keys silently: fail loud on malformed metadata.
- **Change detection (no doc/test/Cargo.lock churn):**
  - Query the crates.io sparse index (`https://index.crates.io/...`, overridable for offline/fixture tests) and git tags (`<crate>-v<version>`) to find each crate's latest published non-yanked stable version and baseline commit/archive.
  - Determine whether a crate has a real code change by comparing its packaged file set (`cargo package --list`) excluding doc-only files (`README*`, `CHANGELOG*`, `MIGRATE*`, `*.md`), tests (`tests/`), benches (`benches/`), examples (`examples/`), `Cargo.lock`, and the root `.rust2-release.json` batch record, against the last published baseline (plus manifest dependency/feature/target changes in `Cargo.toml`).
  - Also scan commits touching the crate since its last tag for conventional-commit breaking markers (`!:` or `BREAKING CHANGE:`) and extract PR `## Impact` sections into the structured plan output for downstream LLM `MIGRATE.md` generation.
  - Respect manually pre-bumped unpublished versions (if `Cargo.toml` already sits above the latest crates.io version on a new minor/major or patch, preserve it rather than double-bumping), while still classifying `requires_gate` by comparing the planned version against the latest published crates.io version rather than whether `Cargo.toml` needed another edit.
- **Group and cascade resolution (single fixed-point solver, never two-pass ping-pong):**
  - A breaking bump (minor on `0.x`, major on `>=1.0`, or any `0.0.x -> 0.0.(x+1)` bump where Cargo's caret range `^0.0.x` is SemVer-incompatible) on any group member lifts every member of that group to the same next compatible baseline (`MAJOR.MINOR.0`, or next `0.0.x` if the group is `0.0.x`). Because `0.0.x` bumps are SemVer-incompatible in Cargo, they intentionally set `requires_gate = true` and open a gated Release PR; repositories wanting zero-PR patch auto-releases for existing `0.0.x` crates promote them to `0.1.0` at cutover.
  - A SemVer-compatible patch bump on a group member bumps only that member's patch; siblings stay untouched.
  - **Dependency requirement compatibility check (no blind "patch is compatible" assumption):** for every workspace normal/build dependency edge `dependent -> dep`, evaluate `dependent`'s actual Cargo `semver::VersionReq` (resolved through workspace inheritance) against `dep`'s planned version. Whenever `VersionReq` rejects the planned version (including `0.0.x` caret requirements like `moq-crypto = "0.0.11"` bumped to `0.0.12`, or explicit `=`/`~` pins), require updating `dependent`'s dependency requirement, schedule `dependent` for at least a patch bump, and flag `dependent` for semver and public-dependency re-checking (so a re-exported incompatible dependency promotes `dependent` to a breaking bump).
  - **Library crates (`lib`/`rlib`/`proc-macro`):** do NOT cascade bumps when a workspace dependency's planned version still satisfies the dependent's Cargo `VersionReq`.
  - **Artifact crates (`bin`/`cdylib`/`staticlib`, e.g. `moq-relay`, `moq-cli`, `moq-ffi`, `libmoq`, `moq-gst`):** DO cascade a patch bump whenever any transitive workspace dependency has a code-change bump (so prebuilt binaries and FFI packages ship library bug fixes), while still ignoring docs-only edits and external `Cargo.lock` churn.
- **Structured output (`plan` and `plan --json`):**
  - Human-readable summary table (crate, published, current, next, kind `none|patch|minor|major`, reason, group) plus deterministic JSON schema carrying crate plans, `requires_gate` (`true` iff any crate's planned version is a minor/major/incompatible jump over its latest published crates.io version, including manually pre-bumped unpublished versions), commit subjects, and extracted `## Impact` sections.

Tests: unit and fixture workspace tests covering (1) the exact `kuic`/`kongest`/`kio` group + non-shared workspace dependency scenario from [moq-dev/moq#10377](https://github.com/moq-dev/moq/pull/10377) proving idempotent convergence across repeated no-op runs (no ping-pong), (2) doc-only and external `Cargo.lock`-only edits producing zero bumps, (3) library non-cascade vs `bin`/`cdylib`/`staticlib` artifact cascade on a workspace library fix, (4) `0.0.x` and pinned `VersionReq` range rejection (`moq-crypto = "0.0.11"` -> `0.0.12`) updating and scheduling affected dependents, (5) breaking bump lifting all group siblings to `.0`, (6) preserving a pre-bumped unpublished minor while still setting `requires_gate = true` against published crates.io state, and (7) rejecting invalid `[workspace.metadata.release]` config loudly.
