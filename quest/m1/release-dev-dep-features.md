# [XS] Track forwarded features on versioned workspace dev-dependencies in rust2-release

## Goal

Include `[features]`-forwarded features in `rust2-release`'s workspace dependency edges and align `index::matching` with the version Cargo resolves on the staged registry so versioned dev-dependencies needing an unpublished or missing feature partition, order, or fail cleanly before `cargo package`. Non-goal: emitting compiler source spans in `rust2-release`.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1524](https://github.com/kixel-ai/rust2/issues/1524)): ✅ fix in m1 so a broken versioned dev-dependency cannot poison the shared `fix` unit (rejected: closing and relying on late `cargo package` errors).

Root cause (from [#1517](https://github.com/kixel-ai/rust2/pull/1517)):

- `dev_edges` / `path_edges` in `release/src/workspace.rs` populates `PathDependency.features` only from inline `dep.features`, ignoring features forwarded from `[features]` (`f = ["b/new-feat"]` and `b?/new-feat`, including renamed dependencies). Because versioned dev-dependencies are not in `normal` edges, `units::partition` (`release/src/units.rs`) and `publish::order` (`release/src/publish.rs`) miss the dependency and schedule the crate into a ready unit before `b` ships.
- `index::matching` in `release/src/index.rs` checks whether any matching non-yanked version supports the features while `release/src/bump.rs` stages `index::latest`, so Cargo can resolve a newer published version lacking the feature.

Implementation:

- Extract forwarded `dep_key/feat` and `dep_key?/feat` entries from `Crate.features` into `PathDependency.features` in `release/src/workspace.rs`.
- Make `index::matching` and staged resolution agree on the effective version Cargo selects (checking whether the newest matching non-yanked version supports the requested features, or failing up front with the owning crate, dependency alias/package, requirement, and missing feature before packaging).
- Preserve [#1474](https://github.com/kixel-ai/rust2/pull/1474)'s ordering of versioned dev edges and stripping of path-only dev edges, and add tests covering forwarded `[features]` on a versioned dev-dependency, two matching published versions where only an older one offers the feature, and a no-candidate failure naming the crate, dependency, and feature.

## Closes

- [#1524](https://github.com/kixel-ai/rust2/issues/1524)
