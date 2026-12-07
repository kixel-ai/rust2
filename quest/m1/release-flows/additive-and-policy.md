# [M] Detect additive API changes and enforce per-crate policy in rust2-release plan

## Goal

Extend `rust2-release plan` and its solver to classify every publishable crate into `fix`, `additive`, or `breaking` (plus `new` for first releases), detect compatible public API additions without forking `cargo-semver-checks`, bump `1.x+` additive releases to `minor` while keeping `0.x` additive releases on `patch`, and enforce optional per-crate ceilings from `[workspace.metadata.release].policy` and CLI `--check` / `--max <fix|additive|breaking>` in PR CI.

Non-goals: forking `cargo-semver-checks`, treating conventional `feat:` commit subjects as `additive`, partitioning workspaces into partial bump units (owned by [partial-units-and-bump](/quest/m1/release-flows/partial-units-and-bump.md)), or managing GitHub release PRs (owned by [pr-loop-and-verify](/quest/m1/release-flows/pr-loop-and-verify.md)).

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ **3-level API classification (`fix`, `additive`, `breaking`) without forking `cargo-semver-checks`:** run `cargo-semver-checks` for both `major` lints (`breaks`) and its built-in `minor` lints (`--release-type patch`, 58 lints in `0.51.0` covering `auto_trait_impl_added`, `function_now_const`, `*_no_longer_non_exhaustive`, `*_marked_deprecated`, `inherent_method_added`, `exhaustive_struct_added`, etc.), and complement it in `release/src/api.rs` with a built-in rustdoc JSON public-API surface diff (covering what `0.51.0` misses: free `pub fn`, `pub trait`, `pub type`, `pub mod`, declarative/proc macros, non-auto trait impls, new variants/fields on `#[non_exhaustive]` types, re-exports, and loosened signatures) plus a public Cargo feature-addition check symmetric to `features()`, newly added library targets, and `[workspace.metadata.release].check` reporting `"bump": "minor"` (rejected: forking `cargo-semver-checks`). Track upstream `cargo-semver-checks` additions via [semver-checks-watch](/quest/m3/semver-checks-watch.md).
- ✅ **Strictly API-driven `additive` detection:** ignore conventional `feat:` commit subjects when classifying `additive`; only rustdoc/semver-checks/Cargo feature additions, new library targets, and external `check` `minor` trigger `additive` (while `!:` / `BREAKING CHANGE:` remain the breaking floor) (rejected: treating `feat:` commits as `additive`).
- ✅ **SemVer `1.x+` minor bumps for `additive`:** extend `solve::Level` (`None`, `Fix`, `Additive`, `Breaking`) so `1.x+` `additive` crates bump to `minor` (`1.2.3 -> 1.3.0`) and `0.x` `additive` crates stay on `patch` (`0.10.3 -> 0.10.4`), since Cargo treats `0.x -> 0.(x+1)` as breaking (rejected: keeping `1.x+` additive on patch). In a `1.x+` version group (`[workspace.metadata.release].groups`), an additive minor bump aligns the group's `MAJOR.MINOR` with level `Additive` (preserving the shared-`MAJOR.MINOR` invariant without falsely marking siblings breaking); `0.0.x` changes remain `Breaking`.
- ✅ **Per-crate policy ceiling in `[workspace.metadata.release]` + CLI `--check` / `--max`:** support optional `policy = { default = "breaking", <crate-or-group> = "fix" | "additive" | "breaking" }` in root `Cargo.toml` (replaces `moq-dev/moq`'s repo-wide `version.json` `phase` with per-crate enforcement), failing loudly on unknown crate/group names, invalid levels, or conflicting crate-vs-group entries. Add `rust2-release plan --check` (enforcing `policy`) and `--max <fix|additive|breaking>` (applying an additional branch-wide ceiling, taking the stricter of the two when both apply, and working with `--candidate <rev>`), exiting nonzero with diagnostics naming every offending crate and its `additions` or `breaks` (rejected: stateless CLI `--deny` only; no enforcement in `rust2-release`). A `new` crate breaks no existing callers but introduces new public API, so `fix` rejects `new` while `additive` and `breaking` allow it.

Implementation notes:

- Extend `plan::CratePlan` (`plan --json`) with `level` (`none | fix | additive | breaking`) and `additions: Vec<Addition>` (parallel to `breaks`, carrying `source`, `id`, `message`, `items`) alongside existing `kind` and `breaking`, and extend external `check` JSON to accept optional `additions: Vec<String>` with `"bump": "minor"`.
- Keep `cargo-semver-checks` major vs minor separation unambiguous: run `cargo-semver-checks` once or classify each failed lint's required level (`major` -> `breaks`, `minor` -> `additions`) without double-reporting a break as an addition.
- Update [release/README.md](/release/README.md) with the new `level`, `additions`, `policy`, `--check`, and `--max` documentation.

Tests:

- Unit and property tests in `release/src/solve.rs` covering `Level::Fix` / `Additive` / `Breaking`, `1.x+` minor vs `0.x` patch additive bumps, `1.x+` group alignment on additive minor bumps, `0.0.x` breaking behavior, and fixed-point idempotency across random workspaces.
- Fixture tests in `release/tests/plan.rs` covering: internal-only edit (`fix`, even with a `feat:` commit), `cargo-semver-checks` minor lints (`#[deprecated]`, `const fn`, `inherent_method_added`), rustdoc additions missed by `0.51.0` (free `pub fn`, `pub trait`, `pub type`, `pub mod`, macro, trait impl, `#[non_exhaustive]` enum variant and struct field), new public Cargo feature, external `check` `minor` + `additions`, `policy` config validation errors (unknown crate/group, conflicting crate-vs-group, invalid level), and `plan --check` / `--max` / `--candidate` passing and failing exits.

## Related

- [Watch upstream cargo-semver-checks for new minor lints](/quest/m3/semver-checks-watch.md) - checks future upstream releases to retire redundant local rustdoc addition checks
