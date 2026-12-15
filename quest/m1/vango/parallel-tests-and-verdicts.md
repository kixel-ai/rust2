# [M] Parallelize vango test targets, fix verdict env keys, and add --host mode

## Goal

Run independent test targets in parallel across `--jobs` in `vango test`, build one canonical sandbox environment used identically for discovery, execution, and verdict hashing so ambient host variables neither break cross-worktree verdict hits nor allow unsound replay, fix mounted Linux doctest native-dir paths, and provide a single `--host` flag combining `--no-sandbox --real-time` for non-deterministic external suites while keeping strict sandbox + deterministic preload as `vango test`'s default.

Non-goals: weakening `vango test`'s default sandbox/preload isolation (required for sound verdict caching and flake detection), or adding `nextest` filterset DSL / retries (tracked in [nextest-class test runner ergonomics](/quest/m2/vango-ecosystem/nextest-runner.md)).

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ keep strict sandbox + deterministic preload as `vango test`'s opinionated default and add one `--host` flag combining `--no-sandbox --real-time` for external suites like `tokio`/`quinn` (rejected: flipping `vango test` default to unisolated host execution; keeping only separate `--no-sandbox` and `--real-time` flags).

- **Cross-target parallel scheduling (`vango/src/harness.rs`, `harness/batch.rs`):**
  - Replace the strictly sequential target loop (`harness.rs:92`) with a global `--jobs` pool that schedules shards from multiple test targets concurrently while preserving Cargo-ordered output reporting and fail-fast semantics.
  - Collapse redundant `--list` discovery invocations (`batch.rs:168-199`, currently up to 3 spawns per target) to a single discovery pass where filters permit, and remove the 1 ms polling loop in Windows `timed.rs:111`.
- **Single effective sandbox environment & airtight verdict keys (`harness/verdict.rs`, `harness/native.rs`, `harness.rs`):**
  - Construct one effective sandbox environment passed identically to test discovery, test execution, and verdict key hashing: strip ambient host-only variables (`USER`, `SSH_AUTH_SOCK`, `XDG_*`, `CARGO_HOME`, ephemeral CI/shell vars) from the actual child process or expose stable guest paths inside the sandbox, preserve meaningful test settings, and hash **every remaining variable the child receives** (never key fewer variables than the test process can observe via `getenv`).
  - Disable verdict replay whenever evidence is incomplete or `--host` is active, avoid hardcoded `/tmp` (`native.rs:35`) in favor of `std::env::temp_dir()`, and translate mounted Linux doctest `native_dirs` (`rustc.rs:674-676`) through `mounts.guest(...)`.
- **Single `--host` flag:** add `--host` on `vango test` as the documented one-flag opt-out combining `--no-sandbox` and `--real-time` (disabling verdict caching).
- **Verify & benchmark:**
  - Extend the existing environment fixture in `vango/crates/vango/tests/build.rs:3060` to prove both cross-worktree hits when stripped ambient variables differ and guaranteed misses when any observable child environment variable changes.
  - Record before/after `vango test` wall time and CPU on `moq` and `rust2` in [bench/build/README.md](/bench/build/README.md).

## Related

- [Verify Vango test parity and retire Swole test and nextest](/quest/m1/vango/test-parity.md) - pairs with transitive native archive verdict keys
- [Replay trusted merge-queue verdicts and pre-warm disjoint merge groups via vangod](/quest/m1/vango/queue-verdict-reuse.md) - directly benefits from clean, sound verdict env keys
