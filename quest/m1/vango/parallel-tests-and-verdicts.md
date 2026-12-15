# [M] Parallelize vango test targets, fix verdict env keys, and add --host mode

## Goal

Run independent test targets in parallel across `--jobs` in `vango test`, eliminate inherited environment leakage that breaks cross-worktree/cross-host test verdict hits, fix mounted Linux doctest native-dir paths, and provide a single `--host` flag combining `--no-sandbox --real-time` for non-deterministic external suites while keeping strict sandbox + deterministic preload as `vango test`'s default.

Non-goals: weakening `vango test`'s default sandbox/preload isolation (required for sound verdict caching and flake detection), or adding `nextest` filterset DSL / retries (tracked in [Hub TLS and nextest runner](/quest/m2/vango-ecosystem/hub-tls-and-nextest.md)).

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ keep strict sandbox + deterministic preload as `vango test`'s opinionated default and add one `--host` flag combining `--no-sandbox --real-time` for external suites like `tokio`/`quinn` (rejected: flipping `vango test` default to unisolated host execution; keeping only separate `--no-sandbox` and `--real-time` flags).

- **Cross-target parallel scheduling (`vango/src/harness.rs`, `harness/batch.rs`):**
  - Replace the strictly sequential target loop (`harness.rs:92`) with a global `--jobs` pool that schedules shards from multiple test targets concurrently while preserving Cargo-ordered output reporting and fail-fast semantics.
  - Collapse redundant `--list` discovery invocations (`batch.rs:168-199`, currently up to 3 spawns per target) to a single discovery pass where filters permit, and remove the 1 ms polling loop in Windows `timed.rs:111`.
- **Sound, portable verdict keys (`harness/verdict.rs`, `harness/native.rs`):**
  - Stop hashing arbitrary ambient host variables (`PATH`, `USER`, `SSH_AUTH_SOCK`, `XDG_*`, `CARGO_HOME`) into test verdict keys (`verdict.rs:120-141`); normalize or allowlist effective test environment variables and avoid hardcoded `/tmp` (`native.rs:35`) in favor of `std::env::temp_dir()`.
  - Fix mounted Linux doctests passing unmapped host `native_dirs` (`rustc.rs:674-676`) by translating them through `mounts.guest(...)`.
- **Single `--host` flag:** add `--host` on `vango test` as the documented one-flag opt-out combining `--no-sandbox` and `--real-time` (explicitly disabling verdict caching since isolation is off).
- **Verify & benchmark:**
  - Verify cross-worktree test verdict hits with differing `PATH`/`USER`/`XDG_*` values while real test-env changes still miss.
  - Record before/after `vango test` wall time and CPU on `moq` and `rust2` in [bench/build/README.md](/bench/build/README.md).

## Related

- [Verify Vango test parity and retire Swole test and nextest](/quest/m1/vango/test-parity.md) - pairs with transitive native archive verdict keys
- [Replay trusted merge-queue verdicts and pre-warm disjoint merge groups via vangod](/quest/m1/vango/queue-verdict-reuse.md) - directly benefits from clean verdict env keys
