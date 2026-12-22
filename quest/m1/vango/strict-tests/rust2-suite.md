# [L] Rewrite rust2's other tests for strict Vango

## Goal

Every default test in the root and `nightly/` workspaces passes under strict `vango test` on Linux and macOS, except the ffi fixtures and the failures caused by Vango's own sandbox, which have their own quests.

## Plan

Follow the [epic's rules](/quest/m1/vango/strict-tests/README.md).

On 2026-12-22, 247 of 1033 root tests outside `fixtures` failed on aarch64 Linux. About 200 are Vango, shim and cache tests, mostly from [the sandbox](/quest/m1/vango/strict-tests/vango-sandbox.md). This quest takes the rest:

- **`rust2-release`** (`release/tests/plan.rs` 22, `release.rs` 11): nested stock Cargo asks crates.io for its index, has no network, then sleeps to retry. Give the fixtures a local registry or vendored crates and run Cargo offline. `vango::metadata::repository_workspaces_match_cargo` has the same cause. `plan::cargo_follows_the_workspace_channel` fails without the sandbox too.
- **Writes in the checkout**: `ffi/cli/src/glue/test.rs` and `cli.rs` (5, in `ffi/cli/.tmp`), `ffi/c/src/glue.rs` (2), `ffi/pack/tests/semver.rs` (3) and `vango/crates/vango/src/cache/test.rs` (2). Write to `CARGO_TARGET_TMPDIR` or a temporary directory. `semver.rs` also needs a Git repository, so create one in scratch.
- **`ffi/tests/exit.rs`**: it polls `try_wait` with a 20 ms sleep. Use a blocking `wait` and leave a hang to Vango's limit.
- **Waits in Vango's own tests** (`build.rs` 16, then `vango-exec`, `vango-cache` and `vangod`): they poll for a daemon socket, lock or child. Await a readiness line, the lock or the exit instead. Test timeouts by moving an injected clock.
- **macOS**: 179 of 246 failures wait on real time, mostly the same tests.
- **`nightly/`**: no comparison has covered this workspace. Run it first and split this quest if its failures make it XL.

`vango-cache`'s `commit_streams_more_files_than_the_descriptor_limit` also fails without the sandbox: find out why.

## Related

- [Run Vango inside its own sandbox](/quest/m1/vango/strict-tests/vango-sandbox.md) - fixes the other Vango test failures, so rerun its list before rewriting a test
