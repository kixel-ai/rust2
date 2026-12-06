# [S] Fix bump staging lock, Windows MAX_PATH, and build.rs config path

## Goal

Fix `rust2-release bump`'s three real staged-registry bugs (concurrent `CARGO_TARGET_DIR` race, Windows `MAX_PATH` `strip_prefix` mismatch, and nested `build.rs` `.cargo/config.toml` discovery) and document the remaining three zero-consumer Cargo layouts as deliberate loud refusals. Non-goal: staging `[patch.crates-io]`, multi-registry same-version collisions, or vendored directory sources until a consumer needs them.

## Plan

Decided 2026-12-06 (maintainer, `/quest-import` on [#1437](https://github.com/kixel-ai/rust2/issues/1437)):

- ✅ Scope to the 3 cheap real bugs (#5 shared `CARGO_TARGET_DIR` lock, #6 Windows `MAX_PATH` `strip_prefix`, #2 nested `build.rs` config discovery) and document zero-consumer #1 (`[patch.crates-io]`), #3 (multi-registry collisions), and #4 (vendored sources, closed duplicate [#1432](https://github.com/kixel-ai/rust2/issues/1432)) as deliberate loud refusals until a consumer needs them (rejected: implementing all 6 items in `bump.rs`).

Implementation notes:

- **Shared `CARGO_TARGET_DIR` race (`release/src/bump.rs:96-122, 265-299`):** take an OS file lock on `<target_dir>/rust2-release/bump.lock` across staging and packaging so concurrent `bump` runs sharing `workspace.target_dir` cannot wipe each other's `staged/` dir or `<target_dir>/package/.cargo/config.toml`.
- **Windows `MAX_PATH` `strip_prefix` (`release/src/workspace.rs:14-25`):** normalize the `\\?\` verbatim prefix inside path-relativizing helpers (`relative()`, `detect.rs:183, 1062`, `plan.rs:103`, `publish.rs:58`, `run.rs:66`) so a root under 260 UTF-16 code units and a member past 260 match cleanly.
- **Nested `build.rs` config discovery (`release/src/bump.rs:96, 121-122`):** place `staged/` under a parent holding `.cargo/config.toml` (or pass config via `CARGO_*` env) so staged dependencies' `build.rs` invocations see the staged source replacement.
- Document `#1`, `#3`, and `#4` as loud refusals in `release/README.md`, and add unit/integration tests for all three fixes.

## Closes

- [#1437](https://github.com/kixel-ai/rust2/issues/1437)
