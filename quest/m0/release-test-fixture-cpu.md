# [S] Cut per-test git and cargo fixture work in rust2-release tests

## Goal

Profile `just release test`'s stubbed fixture floor (~46 CPU-s / 8.6s wall after [PR #1570](https://github.com/kixel-ai/rust2/pull/1570)) and cut repeated per-test `git` and `cargo` subprocess work in `release/tests/plan.rs` and `release/tests/release.rs` so the stubbed suite CPU drops measurably below 46 CPU-s on the same host with zero lost test coverage.

Non-goals: sharing baseline `rustdoc` JSON across the 17 `check_api()` tests (closed in [#1578](https://github.com/kixel-ai/rust2/issues/1578) as negligible overlap), embedding `cargo-semver-checks` in-process (owned by [release-api-diff](/quest/m2/release-api-diff.md)), or stubbing `rust2-release`'s own `bump`/`publish` packaging behavior under test.

## Plan

[PR #1570](https://github.com/kixel-ai/rust2/pull/1570) cut `just release test` from 247.3 to 111.1 CPU-s by stubbing API checks on tests that do not depend on `rustdoc` or `cargo-semver-checks`, leaving ~65 CPU-s in the 17 `check_api()` tests and ~46 CPU-s in the 103 integration tests' own fixture setup (72 tests in `release/tests/plan.rs`, 31 in `release/tests/release.rs`; 86 stubbed by default, 17 calling `check_api()`).

Implementation:
- **Profile first**: measure the stubbed fixture lane on `main` (selecting the tests that already use `Api::Stub`, without exporting `RUST2_RELEASE_TEST_STUB=1` globally over the 17 `check_api()` tests) broken down by subprocess kind (`git`, `cargo package`, `cargo generate-lockfile`, `cargo metadata`, and `rust2-release` itself) so each cut targets measured time.
- **Skip unused `ext` git repo**: `release/tests/release.rs`'s `Fixture::new` currently creates `base/ext` and runs 3 `git` commands (`init`, `add`, `commit`) on every call, even though only manifests containing `{ext}` (`chain_with`'s `internal` crate) reference it. Create `ext` only when `root` or a crate manifest references `{ext}`.
- **Drop redundant `cargo metadata` calls**: `plan.rs`'s `publish()` and `release.rs`'s `publish_by_hand()` each spawn `cargo metadata --no-deps` solely to read member `(name, version, publish)` fields. Read those directly from the fixture manifests in-process with `toml` (already in `release/Cargo.toml`), resolving `version.workspace = true` and `version = { workspace = true }` against root `[workspace.package].version`.
- **In-process `.crate` packing**: `release/Cargo.toml` already depends on `tar` and `flate2`. In `plan.rs`'s `Fixture::publish()` (47 call sites) and `release.rs`'s `Fixture::publish_by_hand()` (18 call sites), pack baseline `<name>-<version>.crate` archives in-process where tests do not assert `cargo package` behavior: write a self-contained normalized `Cargo.toml` inside `<name>-<version>/` (stripping `path` on versioned deps and path-only dev-deps) so `release/src/archive.rs`'s synthetic-workspace `cargo metadata` reads it cleanly, and emit `.cargo_vcs_info.json` (`git.sha1`, `path_in_vcs`, and `dirty`) so moved-crate detection (`release/src/detect.rs`) and publish metadata checks (`release/src/publish.rs`) keep full coverage. Keep real `cargo package` for fixtures whose assertions depend on Cargo's packaging semantics (`include`/`exclude`, workspace manifest inheritance, or `check_api()` baseline parity).
- **Lock-guarded on-disk seed repositories (when justified by the profile)**: `cargo nextest` runs each test in its own process, so for common fixture shapes such as `plan.rs`'s `chain()` (16 call sites) and `release.rs`'s `Fixture::chain()` (15 call sites), cache immutable seed workspaces on disk behind a cross-process file lock (under `CARGO_TARGET_TMPDIR` or `target/tmp/`, keyed by seed definition so test edits invalidate cleanly) and copy a seed into each test's `tempfile::TempDir` before mutation. Keep any committed `{ext}` reference in a seed pointing at an immutable shared read-only `ext` seed directory so copying never rewrites committed files (`Cargo.toml` or `Cargo.lock`) or dirties `HEAD`; rewrite only non-committed harness files (`origin` remote URL in `.git/config`, `index/config.json`, `origin.git/hooks/pre-receive`) so parallel tests never share mutable checkouts, indexes, or refs.
- **Verification**: record same-host before/after CPU time (user + sys including children), wall time, and exact test counts for both the stubbed tests and full `just release test` (with `RUST2_RELEASE_TEST_STUB` unset so all 17 `check_api()` tests run real checks) under parallel `cargo nextest run`, confirming zero lost coverage and no cross-test races.

## Closes

- [#1577](https://github.com/kixel-ai/rust2/issues/1577)

## Related

- [Embed cargo-semver-checks in-process in rust2-release](/quest/m2/release-api-diff.md) - addresses the separate real-API rustdoc and cargo-semver-checks cost
