# [M] Unified host/target profiles and panic=abort builds in vango

## Goal

`vango` resolves host-tool crates (build scripts, proc-macros, and their macro-only dependency subtrees such as `syn`, `quote`, `proc-macro2`, `darling_core`) with their own profile independent of target wildcard overrides, and unifies `dev` and `test` builds under `panic = "abort"` (routing `#[should_panic]` and `catch_unwind` tests to a narrow unwind lane) without double-compiling the dependency graph.

## Plan

Grounded in the 2026-12-09 spike's hardware retired-instruction measurements on `moq`:

- `panic = "abort"` cuts `moq` workspace rebuild instructions by **-17.3%** (`172.57G -> 142.63G`; **-18.4%** with `-C force-unwind-tables=no`) and `moq-net` + `moq-relay` unit test builds by **-21.4%** (`397.24G -> 312.07G`, `-358 MiB` peak RSS) via `-Z panic-abort-tests`.
- On stock Cargo, setting `[profile.dev] panic = "abort"` while `[profile.test]` remains `unwind` splits unit fingerprints and double-compiles every dependency across mixed build/test workflows; `vango` schedules one shared abort dependency graph for `build`, `check`, and `test`, and builds the tiny panic-catching subset (~30 `#[should_panic]` and ~28 `catch_unwind` sites across `moq`'s 6,379 tests) only when needed.
- Host-only crates default to `opt-level = 0` regardless of target `package."*".opt-level`, preventing the ~20% cold CPU regression measured when wildcard target overrides leak into `syn` and proc-macros.

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the vango DAG and profile resolver
