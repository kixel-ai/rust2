# [L] Single-binary test linking and early cutoff in vango

## Goal

`vango test` consolidates a workspace's integration test targets into one linked test binary per crate (or workspace) to eliminate repeated link CPU across parallel test binaries, and skips rebuilding downstream crates when an upstream crate's public API hash is unchanged.

## Plan

- Consolidation: Cargo compiles and links every file under `tests/*.rs` as a separate binary (linking `moq-net`, `tokio`, `rustls`, etc. repeatedly; tracked for `rust2`'s own tests in `#1552`). `vango test` can synthesize one harness crate importing all test modules per package without forcing manual `tests/all.rs` refactors across repositories.
- Early cutoff: wire `vango`'s DAG to rustc's public API hash as soon as upstream's flag lands ([relink](/quest/m3/relink.md)), and fall back to the evidence in [the rustc fork ledger](/quest/m4/fork.md) if upstream stalls.
- Measure both `test-build` and `test-edit` retired instructions on `moq` in [the build-speed benchmark](/bench/build/README.md).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the vango DAG and test runner integration

## Related

- [Relink without rebuilding](/quest/m3/relink.md) - tracks upstream rustc/cargo early-cutoff flags
- [Waiting: a rustc fork](/quest/m4/fork.md) - records rustc-side cutoff evidence if stock rustc cannot supply stable DefIndex/SVH
