# [M] Linux Landlock sandbox, deterministic preload, per-target vangod verdict cache, and foreign runners in vango test

## Goal

Add strict Linux namespace/Landlock sandboxing, deterministic clock/RNG/sleep-abort preload (on Linux and native macOS, preserving `swole`'s `macos-preload` contract), splice-safe per-target content-addressed test verdict caching over [vangod](/vango/README.md#remote-cache), Cargo target-runner chaining and `cross --init` for foreign target runners (`simctl`, `sde`, `qemu`, `wasmtime`, `adb`), and verify parity across `moq` and `rust2` to retire `cargo nextest` and `kixel-ai/swole`'s `quest/m1/test/` epic ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)).

Non-goals: re-implementing launch-table dispatch or core sharded test execution (owned by [test-runner](/quest/m1/vango/test-runner.md)), caching untraced tests or doctests, or adding per-repo test config files.

## Plan

Split from [test-runner](/quest/m1/vango/test-runner.md) on 2026-12-10 so OS-specific sandboxing, preload libraries (requiring Linux + macOS verification), and foreign runner chaining land cleanly after core launch-table execution.

✅ Decided 2026-12-13 (maintainer, `/quest-run`, delegated recommendation): move per-target `vangod` verdict caching here from [test-runner](/quest/m1/vango/test-runner.md) so complete effective-environment keys, runtime read tracing, and safe child reaping are built and tested together while preserving the full splice-safe `vangod` contract (rejected: storing results for untraced tests or adding unused cache machinery in `test-runner`).

- Enable Linux namespace/Landlock sandboxing and deterministic RNG/clock/sleep-abort preload by default (`--no-sandbox`, `--real-time`, `--no-cache` opt-outs).
- **Safe child-specific reaping for runtime read tracing:** use child-specific reaping in `vango-cache` tracing so parallel `Trace::finish` calls never reap sibling test processes (coordinating with [vango-test-trace-echild](/quest/m0/vango-test-trace-echild.md)).
- **Complete effective test environment hashing:** keep test environment handling configless, sound against direct `environ` enumeration (e.g., Rust's `env::vars_os()`, which bypasses `LD_PRELOAD` `getenv` hooks), and compatible with [queue-verdict-reuse](/quest/m1/vango/queue-verdict-reuse.md): instead of a per-consumer allowlist, strip only known per-run/host ephemeral runner and session metadata (`GITHUB_*`, `ACTIONS_*`, `RUNNER_*`, shell/terminal session vars, and worktree-local temp paths remapped to the sandbox) from **both** the sandboxed test process environment and the verdict key, pass the entire remaining environment through to tests, and key per-target verdicts on a digest of that complete remaining effective environment (normalized for worktree/target root tokens where `test-runner` already remaps paths). Verify that `CI_STRICT`, `KIO_LOCK_ORDER`, `KIO_DENY_HOST_TIMERS`, and `PROPTEST_CASES` (read via `env::vars_os()`) reach tests unchanged without aliasing distinct values, while two runs differing only in stripped CI/runner metadata (`GITHUB_RUN_ID`, `GITHUB_SHA`, `GITHUB_REF`, etc.) share one verdict key.
- **Per-target splice-safe `vangod` verdict caching:** wire per-target test verdict caching onto [vangod](/vango/README.md#remote-cache) (`vango-cache`'s per-action input-set and `ActionResult` store, never `mbx-cache` and never the shared unified binary hash). Key each target's verdict on:
  - its captured `.rcgu.o` objects and full transitive build/native/dylib input digests (transitive `.rlib` closure and linked native/dylib inputs),
  - every applied splice/overlay digest from [vango's splicing](/vango/README.md#splice-body-only-edits) affecting any linked crate,
  - every same-package `CARGO_BIN_EXE_*` executable digest,
  - the baseline executable digest for standalone non-captured targets,
  - the complete effective environment digest above, target args, host CPU capabilities, preload digest, batch test list, and **real traced runtime fixture reads** (such as `nightly/ts/tests/spawn.ts` launched by `nightly/ts/tests/runtime.rs`).
  - **No caching without complete evidence:** never store or replay a cached verdict for any target lacking complete runtime fixture-read tracing, complete build/input digests, or applied patch digests when spliced; keep doctests uncached.
- On native macOS, disable only the Linux sandbox and cache reads/writes while retaining native macOS deterministic clock/RNG/sleep preload checks (`swole`'s `macos-preload` contract); disable preload on foreign target runners (`simctl`, `sde`, `qemu`, `wasmtime`, `adb`, `cross --init`).
- Verify full parity across `moq` and `rust2` on Linux and macOS (with foreign runners tested where hosts support them), then close out `swole test` retirement ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)).

## Required

- [Core vango test runner and launch-table dispatch](/quest/m1/vango/test-runner.md) - provides the launch-table runner and sharded execution harness

## Related

- [Fix the ECHILD flake in the vango-cache trace test](/quest/m0/vango-test-trace-echild.md) - coordinates child-specific reaping so parallel `Trace::finish` calls do not reap sibling test children
