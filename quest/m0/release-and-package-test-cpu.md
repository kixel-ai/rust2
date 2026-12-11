# [M] Cut rust2-release and package Python test CPU 8-10x

## Goal

Cut `test release` from 277.1 CPU-s (434 bypassed `rustdoc` invocations across 100 scratch workspaces) to <35 CPU-s and cut `test package` (`ffi/release/test_package.py` + `test_std.py`) from 61.4 CPU-s / 83.7s serial wall time to <15s wall time while keeping end-to-end `rustdoc` + `cargo-semver-checks` verification and offline determinism intact.

Non-goals: embedding `cargo-semver-checks` in-process or replacing `rustdoc` JSON in `rust2-release` production code (owned by [release-api-diff](/quest/m2/release-api-diff.md)), or changing `rust2-release` planning/publishing semantics.

## Plan

Local `rusage` measurements showed `test release` burns **277.06 CPU-s** (203.4s user + 73.6s kernel sys, 38.8s wall) with merge-queue run [48648762191](https://github.com/kixel-ai/rust2/actions/runs/48648762191) logging `0 hits, 0 misses, 493 bypassed (434 rustdoc)`, and `test package` burns **61.36 CPU-s / 83.66s wall** (0.003s in `rust2-std` Rust tests, 99.99% in serial Python `unittest`, including a live npm download of `@babel/parser` via Deno).

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Keep ~10-15 end-to-end `rust2-release` tests on real `cargo doc --output-format=json` + `cargo-semver-checks` (with a shared content-hashed rustdoc fixture cache across tests), and inject a fast API-check stub for the remaining ~85 git/semver/graph/PR state-machine tests (rejected: keeping all 100 tests running real `rustdoc` + `cargo-semver-checks` with only a shared cache, which still spawns ~100 `cargo-semver-checks` and `cargo package` subprocesses).

Implementation:
- **Decouple `rust2-release` planner/workflow tests from `rustdoc`:**
  - Add a clean test-only API-check seam (e.g. an injectable `ApiChecker` trait or test hook in `release/src/api.rs` / test binary env stub) so the ~85 tests in `release/tests/plan.rs` and `release/tests/release.rs` that exercise version solving, git history, tag/PR reconciliation, lockfile updates, policy ceilings, and failure recovery assert deterministic API findings without spawning `cargo doc` or `cargo-semver-checks`.
  - Keep ~10-15 dedicated end-to-end integration tests running real `cargo doc --output-format=json` + `cargo-semver-checks` (covering additions, breaks, private `_` features, moved crates, re-exports, baseline caching, and `cap_lints`), sharing a content-hashed rustdoc JSON fixture cache in `CARGO_TARGET_TMPDIR` across tests so identical baseline `src/lib.rs` bodies build once.
- **Parallelize `test_package.py` and `test_std.py` and remove live network fetches:**
  - Run `ffi/release/test_package.py` and `ffi/release/test_std.py` in parallel across CPU cores (using `pytest -n auto` if already in the dev shell, or a minimal stdlib `concurrent.futures.ProcessPoolExecutor` unittest shard runner requiring zero new dependencies, ensuring every test isolates its `TemporaryDirectory` cleanly without leaking `ResourceWarning`s).
  - Find and eliminate the live `Download https://registry.npmjs.org/@babel%2fparser` call in `ffi/release/test_package.py` so `test package` is 100% offline and deterministic.
- **Verify:** measure before/after local `rusage` CPU-s and wall time for `sh/dispatch.sh test --only=release` and `sh/dispatch.sh test --only=package`, confirming all 153 `rust2-release` tests and all 185 Python packaging tests pass with zero skips or weakened assertions.

## Related

- [Embed cargo-semver-checks in-process and spike direct .rmeta/TyCtxt semver diffing](/quest/m2/release-api-diff.md) - cuts production `rust2-release` API-check CPU too
- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - caches `rustdoc` invocations fleet-wide once cut over
