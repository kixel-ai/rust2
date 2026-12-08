# [XS] Track forwarded features on versioned workspace dev-dependencies in rust2-release

## Goal

Include `[features]`-forwarded features in `rust2-release`'s workspace dependency edges so `index::matching`, unit partitioning, publish ordering, and registry staging agree on the published version that satisfies a versioned dev-dependency's full effective features (or fail cleanly up front when no published candidate offers them). Non-goal: emitting compiler source spans in `rust2-release`.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1524](https://github.com/kixel-ai/rust2/issues/1524)): ✅ fix in m1 so a broken versioned dev-dependency cannot poison the shared `fix` unit (rejected: closing and relying on late `cargo package` errors).

Root cause (from [#1517](https://github.com/kixel-ai/rust2/pull/1517)):

- `dev_edges` / `path_edges` in `release/src/workspace.rs` populates `PathDependency.features` only from inline `dep.features`, ignoring features forwarded from `[features]` (`f = ["b/new-feat"]` and `b?/new-feat`, including renamed dependencies). Because versioned dev-dependencies are not in `normal` edges, `units::partition` (`release/src/units.rs`), `publish::order` (`release/src/publish.rs`), and `bump::package` (`release/src/bump.rs`) miss the forwarded feature, scheduling the crate into a ready unit before `b` ships and failing late in `cargo package`.

Implementation:

- Extract forwarded `dep_key/feat` and `dep_key?/feat` entries from `Crate.features` into `PathDependency.features` in `release/src/workspace.rs`, feeding them into the existing feature-filtered `index::matching` selection so older published versions that satisfy both `req` and the forwarded features remain valid candidates (do not restrict `index::matching` to only `index::latest`, since Cargo's resolver falls back to an older matching version when a newer patch removed a feature).
- Verify with a staged two-version reproduction (e.g. `b@1.1` has the feature, `b@1.2` does not) that `bump::package` stages `b@1.1` alongside `b@1.2` and `cargo package` resolves `b@1.1` cleanly; if any staging/resolution mismatch still arises, fail up front with the owning crate, dependency alias/package, requirement, and missing feature before packaging.
- Preserve [#1474](https://github.com/kixel-ai/rust2/pull/1474)'s ordering of versioned dev edges and stripping of path-only dev edges, and add tests covering forwarded `[features]` on a versioned dev-dependency, two matching published versions where only the older one offers the feature, and a no-candidate failure naming the crate, dependency, and feature.

## Closes

- [#1524](https://github.com/kixel-ai/rust2/issues/1524)
