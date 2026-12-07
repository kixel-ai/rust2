# [M] Partition workspace plans into independent release units and support partial bump

## Goal

Partition `rust2-release plan` into independent release units (one combined `fix` unit for eligible fix-only crates, plus one gated unit per independent `additive`, `breaking`, or `new` root) without rewriting git history, and extend `rust2-release bump` with `--unit <slug>` so it bumps, lockfile-updates, runs `post-bump`, and verifies staged-registry `cargo package` for a single chosen unit while leaving unrelated unreleased crates untouched.

Non-goals: cherry-picking individual commits within a single crate that mixes fix and breaking commits on the same branch, or opening/merging GitHub PRs (owned by [pr-loop-and-verify](/quest/m1/release-flows/pr-loop-and-verify.md)).

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ **Independent gated units per root (`additive`, `breaking`, `new`):** build gated release units as connected components over Cargo coupling edges (shared version group when the group moves together, shared `version.workspace = true`, dependents whose workspace path requirement rejects the dependency's planned version, dependents whose published API exposes a breaking dependency, and artifact crates depending on a crate in the unit). Two gated roots merge into one unit only when coupled through those edges; disjoint breaking/additive/new roots become separate units with deterministic slugs (`breaking-<root>`, `additive-<root>`, `new-<root>`, where `<root>` is the group name or lexicographically first root crate, and flow precedence is `breaking` > `new` > `additive`) (rejected: one combined breaking PR and one combined additive PR per workspace).
- ✅ **Gate first releases (`Kind::New`) separately:** treat `new` crates as gated units (`auto_merge = false`), never bundling them into the auto-merged `fix` unit (rejected: auto-merging first releases with fixes).
- ✅ **Conservative hold-back of coupled fix crates:** hold back any `fix` crate that transitively depends (via normal or build dependencies) on any crate in a held-back `additive`, `breaking`, or `new` unit, so every auto-published fix crate is tested by release CI against the exact workspace dependency code that ships (rejected: holding back only on breaking dependencies; optimistically publishing whenever `cargo package` compiles against the published dependency version).
- ✅ **One combined `fix` unit:** place all remaining eligible `fix` crates (whose transitive workspace dependencies are unchanged or in the same `fix` batch) into one combined `fix` unit (`slug = "fix"`, `auto_merge = true`) (rejected: one fix PR per independent fix crate).

Implementation notes:

- Add `units: Vec<ReleaseUnit>` to `plan::Plan` (`plan --json`), where each unit reports `slug`, `flow` (`fix | additive | breaking | new`), `auto_merge`, `crates` (subset of planned crates with their `current`/`next`/updates), `commits` (deduplicated PR/commit lines across the unit's crates), `additions`, and `breaks`.
- Ensure solving for a single unit is exact and Cargo-consistent: bumping ONLY that unit's crates (leaving held-back crates at their current manifest versions) updates only the manifests and path requirements inside that unit, refreshes `Cargo.lock` for workspace members, runs `post-bump`, and runs staged-registry `cargo package --locked --allow-dirty` ONLY for the unit's crates against already-published versions of unbumped workspace crates plus the unit's own newly packaged crates.
- Extend `rust2-release bump` to accept `--unit <slug>` (failing loudly if `<slug>` matches no planned unit; omitting `--unit` continues to bump the full workspace plan or fails if partial units are required, documented cleanly in [release/README.md](/release/README.md)).

Tests:

- Unit and property tests verifying unit partitioning: disjoint breaking crates split into two units; breaking roots sharing a group, `version.workspace = true`, or a dependent whose requirement breaks for both merge into one unit; a `fix` crate transitively depending on a held-back `additive`, `breaking`, or `new` crate is held back; independent `fix` crates coalesce into one `fix` unit; `new` crates form manual-merge gated units.
- Fixture tests in `release/tests/release.rs` verifying `rust2-release bump --unit fix` bumps and staged-packages only the eligible fix crates while leaving a disjoint breaking crate's `Cargo.toml` untouched, and `rust2-release bump --unit breaking-<root>` bumps and staged-packages only that breaking unit while leaving a disjoint breaking unit untouched.

## Required

- [Detect additive API changes and enforce per-crate policy in rust2-release plan](/quest/m1/release-flows/additive-and-policy.md) - supplies 3-level `fix`/`additive`/`breaking` classification and `additions` data that unit partitioning depends on
