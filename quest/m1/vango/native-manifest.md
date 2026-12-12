# [M] Native Cargo.toml and Cargo.lock reader in vango

## Goal

`vango` reads a workspace's manifests and `Cargo.lock` itself, with no `cargo metadata` subprocess, and produces the same package graph: members, default members, targets with Cargo's auto-discovery, dependency declarations (renames, platform tables, `[workspace.dependencies]` inheritance, `[patch]`), features, and lock-resolved edges. A manifest or lockfile it cannot read exactly is an error naming the file and span.

Non-goals: resolving versions when `Cargo.lock` is missing or stale (Cargo still owns `cargo generate-lockfile` and `cargo update`), or fetching registry and git sources that are not already in `CARGO_HOME`.

## Plan

[PR #1619](https://github.com/kixel-ai/rust2/pull/1619) built `vango`'s graph on `cargo metadata --locked --all-features` as a bootstrap adapter, which costs a Cargo process per command and is the only Cargo code left on `vango`'s path.

- Replace `vango/crates/vango/src/workspace.rs`'s loader with a native reader behind the same `Workspace` shape, so `feature.rs` and `unit.rs` stay unchanged.
- Prove equivalence differentially: the native reader's packages and resolve match `cargo metadata`'s on the `tests/graph.rs` fixture, `rust2`, and `moq`, and the existing unit-graph differential test keeps passing.
- Measure the per-command wall and CPU time saved on `moq`.

## Related

- [vango lint](/quest/m2/vango-lint.md) - builds its single-pass checks on this reader
