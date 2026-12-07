# [S] Plan crates inheriting [workspace.package] version in lockstep

## Goal

Infer a full-version lockstep constraint inside `rust2-release`'s solver for publishable crates inheriting `[workspace.package] version` (`version.workspace = true`), resolving the contradiction where `plan` outputs independent versions that `bump` then refuses. Non-goal: changing independent-patch `groups` behavior for crates with their own version fields.

## Plan

- On `HEAD`, `release/src/bump.rs:347-371` refuses any plan where crates with `version.workspace = true` plan different versions, while `release/src/workspace.rs:28-44` and `release/src/solve.rs:18-38` ignore `version.workspace = true`.
- Record `version.workspace = true` on `Crate` in `workspace.rs` (reusing the manifest parsing pattern from `detect.rs:925-936`), add full-version lockstep propagation inside `solve.rs`'s fixed-point loop so lifted crates properly trigger dependent requirement updates, `exposes` checks, `recheck`, `groups` alignment, and unpublished (`published: None`) inheritors, while keeping non-publishable inheritors out of the publish batch (updating their version in `bumps` for `Cargo.lock`/path-dep checks).
- Keep `bump.rs`'s refusal as a defensive invariant, update `release/README.md:221-223`, and add solver, random-invariant, and end-to-end `bump` tests covering mixed publishable, unpublished, and non-publishable `[workspace.package] version` inheritors.

## Closes

- [#1351](https://github.com/kixel-ai/rust2/issues/1351)
