# [M] Linux Landlock sandbox, deterministic preload, and foreign runners in vango test

## Goal

Add strict Linux namespace/Landlock sandboxing, deterministic clock/RNG/sleep-abort preload (on Linux and native macOS, preserving `swole`'s `macos-preload` contract), Cargo target-runner chaining and `cross --init` for foreign target runners (`simctl`, `sde`, `qemu`, `wasmtime`, `adb`), and verify parity across `moq` and `rust2` to retire `cargo nextest` and `kixel-ai/swole`'s `quest/m1/test/` epic ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)).

Non-goals: re-implementing launch-table dispatch or `vangod` cache wiring (owned by [test-runner](/quest/m1/vango/test-runner.md)), or adding per-repo test config files.

## Plan

Split from [test-runner](/quest/m1/vango/test-runner.md) on 2026-12-10 so OS-specific sandboxing, preload libraries (requiring Linux + macOS verification), and foreign runner chaining land cleanly after core launch-table execution.

- Enable Linux namespace/Landlock sandboxing and deterministic RNG/clock/sleep-abort preload by default (`--no-sandbox`, `--real-time`, `--no-cache` opt-outs).
- Keep test environment handling configless: pass the caller's test environment into the sandbox rather than scrubbing it with a hardcoded allowlist, and record every environment variable a test actually reads (set or unset) via the preload—just as [test-runner](/quest/m1/vango/test-runner.md) records runtime fixture reads—keying per-target verdicts on those observed env reads. Verify with `CI_STRICT`, `KIO_LOCK_ORDER`, `KIO_DENY_HOST_TIMERS`, and `PROPTEST_CASES` that behavior-changing variables reach tests unchanged and distinct values never alias cached verdicts.
- On native macOS, disable only the Linux sandbox and cache reads/writes while retaining native macOS deterministic clock/RNG/sleep preload checks (`swole`'s `macos-preload` contract); disable preload on foreign target runners (`simctl`, `sde`, `qemu`, `wasmtime`, `adb`, `cross --init`).
- Verify full parity across `moq` and `rust2` on Linux and macOS (with foreign runners tested where hosts support them), then close out `swole test` retirement ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)).

## Required

- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - provides the launch-table runner and sharded execution harness
