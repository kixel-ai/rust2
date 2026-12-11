# [S] Cut per-test git and cargo fixture work in rust2-release tests

## Goal

Profile `just release test`'s stubbed fixture floor (~46 CPU-s / 8.6s wall after [PR #1570](https://github.com/kixel-ai/rust2/pull/1570)) and cut repeated per-test `git` and `cargo` subprocess work in `release/tests/plan.rs` and `release/tests/release.rs` so the stubbed suite CPU drops measurably below 46 CPU-s on the same host with zero lost test coverage.

Non-goals: sharing baseline `rustdoc` JSON across the 17 `check_api()` tests (closed in [#1578](https://github.com/kixel-ai/rust2/issues/1578) as negligible overlap), embedding `cargo-semver-checks` in-process (owned by [release-api-diff](/quest/m2/release-api-diff.md)), or stubbing `rust2-release`'s own `bump`/`publish` packaging behavior under test.

## Plan

[PR #1570](https://github.com/kixel-ai/rust2/pull/1570) cut `just release test` from 247.3 to 111.1 CPU-s by stubbing API checks on tests that do not depend on `rustdoc` or `cargo-semver-checks`, leaving ~65 CPU-s in the 17 `check_api()` tests and ~46 CPU-s in the 103 tests' own fixture setup (72 tests in `release/tests/plan.rs`, 31 in `release/tests/release.rs`).

Implementation:
- **Profile first**: measure the stubbed lane on `main` (all tests with `RUST2_RELEASE_TEST_STUB=1`) broken down by subprocess kind (`git`, `cargo package`, `cargo generate-lockfile`, `cargo metadata`, and `rust2-release` itself) so each optimization targets measured time.
- **Lock-guarded on-disk seed repositories**: `cargo nextest` runs each test in its own process, so cache a small set of immutable seed workspaces on disk behind a cross-process file lock (under `CARGO_TARGET_TMPDIR` or `target/tmp/`, keyed by seed definition so test edits invalidate cleanly) for common fixture shapes such as `plan.rs`'s `chain()` (17 calls) and `release.rs`'s `Fixture::chain()` (16 calls). Copy a seed into each test's `tempfile::TempDir` before mutation, rewriting embedded absolute paths (`origin` remote URL, `index/config.json` `dl` URL, `origin.git/hooks/pre-receive`, and `{ext}` git URL where used) so parallel tests never share mutable checkouts, indexes, or refs.
- **In-process `.crate` packing**: `release/Cargo.toml` already depends on `tar` and `flate2`. In `plan.rs`'s `Fixture::publish()` (47 calls) and `release.rs`'s `Fixture::publish_by_hand()` (18 calls), pack baseline `<name>-<version>.crate` archives in-process where tests do not assert `cargo package` behavior, writing a self-contained normalized `Cargo.toml` inside `<name>-<version>/` (stripping `path` on versioned deps and path-only dev-deps) so `release/src/archive.rs`'s synthetic-workspace `cargo metadata` reads it cleanly. Keep real `cargo package` for fixtures whose assertions depend on Cargo's packaging semantics (`include`/`exclude`, workspace manifest inheritance, or `check_api()` baseline parity).
- **Skip unused `ext` git repo**: `release/tests/release.rs`'s `Fixture::new` currently creates `base/ext` and runs 3 `git` commands (`init`, `add`, `commit`) on every call, even though only manifests containing `{ext}` (`chain_with`'s `internal` crate) reference it. Create `ext` only when `root` or a crate manifest references `{ext}`.
- **Drop redundant `cargo metadata` calls**: `plan.rs`'s `publish()` and `release.rs`'s `publish_by_hand()` each spawn `cargo metadata --no-deps` solely to read member `(name, version, publish)` fields. Read those directly from the fixture manifests in-process with `toml` (already in `release/Cargo.toml`).
- **Verification**: record same-host before/after CPU time (user + sys including children), wall time, and exact test counts for both the stubbed lane and full `just release test` under parallel `cargo nextest run`, confirming zero lost coverage and no cross-test races.

## Closes

- [#1577](https://github.com/kixel-ai/rust2/issues/1577)

## Related

- [Embed cargo-semver-checks in-process in rust2-release](/quest/m2/release-api-diff.md) - addresses the separate real-API rustdoc and cargo-semver-checks cost
