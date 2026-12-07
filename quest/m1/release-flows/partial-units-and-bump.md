# [M] Partition workspace plans into independent release units and support partial bump

## Goal

Partition `rust2-release plan` into independent release units (one combined `fix` unit for eligible fix-only crates, plus one gated unit per independent `additive`, `breaking`, or `new` root) without rewriting git history, and extend `rust2-release bump` with `--unit <slug>` so it bumps, lockfile-updates, runs `post-bump`, and verifies staged-registry `cargo package` for a single chosen unit while leaving unrelated unreleased crates untouched.

Non-goals: cherry-picking individual commits within a single crate that mixes fix and breaking commits on the same branch, or opening/merging GitHub PRs (owned by [pr-loop-and-verify](/quest/m1/release-flows/pr-loop-and-verify.md)).

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ **Independent gated units per root (`additive`, `breaking`, `new`):** build gated release units as connected components over mandatory Cargo/version coupling edges (shared version group when the group moves together, shared `version.workspace = true`, dependents whose workspace path requirement rejects the dependency's planned version, dependents whose published API exposes a breaking dependency, and mutual dev-dependency cycles with no published satisfier). Two gated roots merge into one unit only when coupled through those edges; disjoint breaking/additive/new roots become separate units with deterministic slugs (`breaking-<root>`, `additive-<root>`, `new-<root>`, where `<root>` is the group name or lexicographically first root crate, and flow precedence is `breaking` > `new` > `additive`) (rejected: one combined breaking PR and one combined additive PR per workspace).
- ✅ **Gate first releases (`Kind::New`) separately:** treat `new` crates as gated units (`auto_merge = false`), never bundling them into the auto-merged `fix` unit (rejected: auto-merging first releases with fixes).
- ✅ **Conservative hold-back of dependents on unpublished gated units:** hold back any crate (whether `fix`, `additive`, `breaking`, or `new`) that transitively depends (via normal or build dependencies) on a changed crate in another unpublished gated unit, or whose packaged dependency requirement has no satisfying published version on the index outside its own unit. This guarantees that (1) every auto-published fix crate is tested by release CI against the exact workspace dependency code that ships, and (2) an upstream additive or breaking unit (e.g. `additive-kio`) ships cleanly on its own first instead of producing a broken downstream PR (`breaking-moq-relay` calling new `kio` APIs or requiring an unpublished version), which automatically unblocks once the upstream unit publishes (rejected: holding back only on breaking dependencies; optimistically publishing whenever `cargo package` compiles against the published dependency version).
- ✅ **One combined `fix` unit:** place all remaining unblocked `fix` crates (whose transitive workspace dependencies are unchanged or in the same `fix` batch) into one combined `fix` unit (`slug = "fix"`, `auto_merge = true`) (rejected: one fix PR per independent fix crate).

Implementation notes:

- Add `units: Vec<ReleaseUnit>` and `blocked: Vec<BlockedCrate>` to `plan::Plan` (`plan --json`), where each unit reports `slug`, `flow` (`fix | additive | breaking | new`), `auto_merge`, `crates` (subset of planned crates with their `current`/`next`/updates and per-crate commit lines), `commits` (deduplicated PR/commit lines across the unit's crates), `additions`, and `breaks`, and `blocked` names each held-back crate with its `blocked_by` unit slug(s).
- Ensure solving for a single unit keeps the entire workspace Cargo-resolvable while scoping publication to the selected unit: bump ONLY the unit's publishable crates (and `[workspace.package] version` if the unit inherits it), and repair any workspace path requirement (including private crates and dev-dependencies, as `bump` already does) that rejects a version moved by that edit, while leaving unrelated publishable crates at their current versions. Then run `cargo update --workspace`, `post-bump` (when manifests changed), and staged-registry `cargo package --locked --allow-dirty` ONLY for the unit's publishable crates against already-published versions of unbumped workspace crates plus the unit's own newly packaged crates.
- Extend `rust2-release bump` to accept `--unit <slug>` (failing loudly if `<slug>` matches no unblocked planned unit; omitting `--unit` continues to bump the full workspace plan, documented cleanly in [release/README.md](/release/README.md)).

Tests:

- Unit and property tests verifying unit partitioning: disjoint breaking crates split into two units; breaking roots sharing a group, `version.workspace = true`, or a dependent whose requirement breaks for both merge into one unit; a `fix` or gated crate transitively depending on a changed crate in another unpublished gated unit (or requiring a version not yet published on the index) is held back with `blocked_by` naming the upstream unit; independent unblocked `fix` crates coalesce into one `fix` unit; `new` crates form manual-merge gated units.
- Fixture tests in `release/tests/release.rs` verifying `rust2-release bump --unit fix` bumps and staged-packages only the eligible fix crates while leaving a disjoint breaking crate's `Cargo.toml` untouched, `rust2-release bump --unit breaking-<root>` bumps and staged-packages only that breaking unit while leaving a disjoint breaking unit untouched, and a private workspace crate with an exact dev-dependency pin on a workspace-version inheritor is repaired so Cargo stays resolvable without entering the publish batch.

## Required

- [Detect additive API changes and enforce per-crate policy in rust2-release plan](/quest/m1/release-flows/additive-and-policy.md) - supplies 3-level `fix`/`additive`/`breaking` classification and `additions` data that unit partitioning depends on
