# [M] Linux Landlock sandbox, deterministic preload, and foreign runners in vango test

## Goal

Add strict Linux namespace/Landlock sandboxing, deterministic clock/RNG/sleep-abort preload (on Linux and native macOS, preserving `swole`'s `macos-preload` contract), Cargo target-runner chaining and `cross --init` for foreign target runners (`simctl`, `sde`, `qemu`, `wasmtime`, `adb`), and verify parity across `moq` and `rust2` to retire `cargo nextest` and `kixel-ai/swole`'s `quest/m1/test/` epic ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)).

Non-goals: re-implementing launch-table dispatch or `vangod` cache wiring (owned by [test-runner](/quest/m1/vango/test-runner.md)), or adding per-repo test config files.

## Plan

Split from [test-runner](/quest/m1/vango/test-runner.md) on 2026-12-10 so OS-specific sandboxing, preload libraries (requiring Linux + macOS verification), and foreign runner chaining land cleanly after core launch-table execution.

- Enable Linux namespace/Landlock sandboxing and deterministic RNG/clock/sleep-abort preload by default (`--no-sandbox`, `--real-time`, `--no-cache` opt-outs).
- Keep test environment handling configless, sound against direct `environ` enumeration (e.g., Rust's `env::vars_os()`, which bypasses `LD_PRELOAD` `getenv` hooks), and compatible with [queue-verdict-reuse](/quest/m1/vango/queue-verdict-reuse.md): instead of a per-consumer allowlist, strip only known per-run/host ephemeral runner and session metadata (`GITHUB_*`, `ACTIONS_*`, `RUNNER_*`, shell/terminal session vars, and worktree-local temp paths remapped to the sandbox) from **both** the sandboxed test process environment and the verdict key, pass the entire remaining environment through to tests, and key per-target verdicts on a digest of that complete remaining effective environment (normalized for worktree/target root tokens where `test-runner` already remaps paths). Verify that `CI_STRICT`, `KIO_LOCK_ORDER`, `KIO_DENY_HOST_TIMERS`, and `PROPTEST_CASES` (read via `env::vars_os()`) reach tests unchanged without aliasing distinct values, while two runs differing only in stripped CI/runner metadata (`GITHUB_RUN_ID`, `GITHUB_SHA`, `GITHUB_REF`, etc.) share one verdict key.
- On native macOS, disable only the Linux sandbox and cache reads/writes while retaining native macOS deterministic clock/RNG/sleep preload checks (`swole`'s `macos-preload` contract); disable preload on foreign target runners (`simctl`, `sde`, `qemu`, `wasmtime`, `adb`, `cross --init`).
- Verify full parity across `moq` and `rust2` on Linux and macOS (with foreign runners tested where hosts support them), then close out `swole test` retirement ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)).

## Required

- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - provides the launch-table runner and sharded execution harness
