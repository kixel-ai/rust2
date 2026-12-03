# [M] Workspace change detection, shared-minor version groups, and deterministic plan

## Goal

Add the `release/` standalone Cargo workspace (`rust2-release` binary, exported as `packages.release` in `flake.nix` and wired into `justfile` and `sh/dispatch.sh`) implementing `rust2-release plan [--json]`, which deterministically computes each publishable crate's next version from git history, crates.io sparse-index state, packaged source diffs, shared-minor/independent-patch groups, artifact-crate cascades, and conventional-commit breaking floors.

Non-goals: running `cargo-semver-checks` or external checkers, mutating manifests, or publishing to crates.io.

## Plan

Implements the core planner for [rust2-release](/quest/m1/release/README.md) with all decisions recorded on 2026-12-02:

- **Workspace layout:** standalone `[workspace]` under `release/` (like `kla/`), wired into `flake.nix` (`packages.release`), `justfile`, and `sh/dispatch.sh` so `just ci` checks and tests it on edits to `release/`.
- **Configless default + `[workspace.metadata.release]`:**
  - Discover publishable crates via `cargo metadata --locked --no-deps` (`publish != []`), requiring zero config when a repo has no version groups or hooks.
  - Parse optional `[workspace.metadata.release]` in the root `Cargo.toml`:
    - `groups`: named sets of crates sharing one `MAJOR.MINOR` with independent `PATCH` (e.g. `moq`, `kuic` = `["kuic", "kuic-sock", "kongest"]`, `kio` = `["kio", "kio-macros"]`). Reject unknown crate names, duplicate membership across groups, unpublished members, or mismatched current `MAJOR.MINOR` within a group with a clear error.
    - `post-bump`: optional command list (e.g. `["just", "rs", "cargo-nix"]`) validated as syntax here and executed by the bumper.
    - `check`: optional external checker command list (JSON contract defined for the semver quest).
  - Never accept unknown keys silently: fail loud on malformed metadata.
- **Change detection (no doc/test/Cargo.lock churn):**
  - Query the crates.io sparse index (`https://index.crates.io/...`, overridable for offline/fixture tests) and git tags (`<crate>-v<version>`) to find each crate's latest published non-yanked stable version and baseline commit/archive.
  - Determine whether a crate has a real code change by comparing its packaged file set (`cargo package --list`) excluding doc-only files (`README*`, `CHANGELOG*`, `MIGRATE*`, `*.md`), tests (`tests/`), benches (`benches/`), examples (`examples/`), and `Cargo.lock`, against the last published baseline (plus manifest dependency/feature/target changes in `Cargo.toml`).
  - Also scan commits touching the crate since its last tag for conventional-commit breaking markers (`!:` or `BREAKING CHANGE:`) and extract PR `## Impact` sections into the structured plan output for downstream LLM `MIGRATE.md` generation.
  - Respect manually pre-bumped unpublished versions (if `Cargo.toml` already sits above the latest crates.io version on a new minor/major, preserve it rather than double-bumping).
- **Group and cascade resolution (single fixed-point solver, never two-pass ping-pong):**
  - A breaking bump (minor on `0.x`, major on `>=1.0`) on any group member lifts every member of that group to the same next `MAJOR.MINOR.0` (including unchanged members).
  - A patch bump on a group member bumps only that member's patch; siblings stay untouched.
  - **Library crates (`lib`/`rlib`/`proc-macro`):** do NOT cascade patch bumps when a workspace dependency bumps a compatible patch (`^0.22`). If a workspace dependency takes a breaking bump, mark the dependent for at least a patch bump (to update its dependency requirement) and flag it for semver re-check (so the semver pass can promote it to breaking if re-exported types broke).
  - **Artifact crates (`bin`/`cdylib`/`staticlib`, e.g. `moq-relay`, `moq-cli`, `moq-ffi`, `libmoq`, `moq-gst`):** DO cascade a patch bump whenever any transitive workspace dependency has a code-change bump (so prebuilt binaries and FFI packages ship library bug fixes), while still ignoring docs-only edits and external `Cargo.lock` churn.
- **Structured output (`plan` and `plan --json`):**
  - Human-readable summary table (crate, current, next, kind `none|patch|minor|major`, reason, group) plus deterministic JSON schema carrying crate plans, `requires_gate` (`true` iff any crate or group takes a minor/major bump), commit subjects, and extracted `## Impact` sections.

Tests: unit and fixture workspace tests covering (1) the exact `kuic`/`kongest`/`kio` group + non-shared workspace dependency scenario from [moq-dev/moq#10377](https://github.com/moq-dev/moq/pull/10377) proving idempotent convergence across repeated no-op runs (no ping-pong), (2) doc-only and external `Cargo.lock`-only edits producing zero bumps, (3) library non-cascade vs `bin`/`cdylib`/`staticlib` artifact cascade on a workspace library fix, (4) breaking bump lifting all group siblings to `.0`, (5) preserving a pre-bumped unpublished minor, and (6) rejecting invalid `[workspace.metadata.release]` config loudly.
