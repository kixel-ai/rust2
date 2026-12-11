# [M] Core vango test runner, launch-table dispatch, and per-target vangod cache

## Goal

`vango test` executes compiled test targets through the launch table from [test-linking](/quest/m1/vango/test-linking.md) (inside [seeded-incremental](/quest/m1/vango/seeded-incremental.md)'s canonical Linux mount namespace when compiled there) with parallel sharded `--test-threads=1` batches, per-test `--timeout` bounds and solo-retry, fused `clippy-driver` (`warnings = deny`), JUnit XML output, and per-target content-addressed test-result caching over [vangod](/quest/m0/vango-cache/remote-hub-and-s3.md) (splice-safe), establishing the `quest test` boundary ahead of sandboxing/preload in [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md).

Non-goals: Linux Landlock sandboxing, deterministic clock/RNG/sleep-abort preload, and foreign target runners (split to [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md)); moving `swole`'s `sim`/`quick`/`bench` harness into `vango`; introducing per-repo test config files; or duplicating `quest test`'s polyglot task orchestration.

## Plan

Decided 2026-12-09 and 2026-12-10 (maintainer, `/quest-plan`): ✅ fold `swole test` into `vango test` ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)), split into core launch-table/cache/clippy/JUnit runner here (`[M]`) plus sandboxing/preload/foreign runners in [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md) (`[M]`), add an explicit `Required` on [seeded-incremental](/quest/m1/vango/seeded-incremental.md) for the `/vango/ws` runtime mount contract, and wire per-target test verdict caching onto [vangod](/quest/m0/vango-cache/remote-hub-and-s3.md) rather than `mbx-cache`.

- **Per-target launch dispatch:** consume [test-linking](/quest/m1/vango/test-linking.md)'s launch table for both `--list` discovery and sharded execution with each target package's `current_dir`, `CARGO_MANIFEST_DIR`, and `CARGO_BIN_EXE_*`. When a binary was compiled inside [seeded-incremental](/quest/m1/vango/seeded-incremental.md)'s canonical Linux mount namespace, launch the test binary and its child processes (such as Node in `nightly/ts/tests/runtime.rs`) inside the matching user+mount namespace binding `<worktree> -> /vango/ws` and matching `/vango/out/<unit-id>` dirs:
  - merged ELF targets -> their `(target_triple, panic_strategy)` unified binary with `VANGO_TEST_ID=<tid>`;
  - isolated custom-`#[global_allocator]`, `current_exe()`-introspecting, and non-ELF/foreign targets -> their standalone executable;
  - dual-entry `bin` targets (once [vango-dedup-lib-test](/quest/m2/vango-dedup-lib-test.md) lands) -> `VANGO_RUN_TESTS=1` stripped immediately on startup.
- **Per-target splice-safe cache keys (`vangod`):** in `vango-cache`'s per-action input-set and `ActionResult` store, replace `binary_hash` with the content hashes of that specific target's `.rcgu.o` objects, its transitive `.rlib` closure, every applied splice/overlay digest from [vango-elf-splicing](/quest/m2/vango-elf-splicing.md) affecting any linked crate, and every same-package `CARGO_BIN_EXE_*` executable (never the shared unified binary hash), while retaining all non-binary cache-key inputs (target env/args, host CPU capabilities, preload digest, batch test list, and **traced runtime fixture reads** such as `nightly/ts/tests/spawn.ts` launched by `nightly/ts/tests/runtime.rs`). Keep verdict caching disabled for any target lacking runtime fixture-read tracing (until [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md) or tracing here captures runtime reads) and bypass caching for any spliced entry lacking applied patch digests so edits to external fixture files or spliced code can never replay a stale passing verdict.
- **Per-test timeouts, clippy, and `quest test` boundary:** preserve startup deadline and reset `--timeout` (default `60s`) per `libtest` case (bounding non-`libtest` executables whole), zero retries, solo-retry on batch failure to isolate shared-state leaks, fused `clippy-driver` + `warnings = deny` (`--no-clippy`, `--allow-warnings`), `-p <pkg>` package filters, and JUnit XML (`crate` / `crate::target`). `vango test` owns Rust-internal builds and per-target Rust test caching; `quest test` invokes `vango test` as a plain command and owns polyglot non-Rust orchestration.

## Required

- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - produces the per-target launch table, unified/isolated executables, and per-target object/rlib digests
- [Canonical-mount seeded incremental across local worktrees in vango](/quest/m1/vango/seeded-incremental.md) - defines the `/vango/ws` and `/vango/out/<unit-id>` mount contract that test execution must mirror
- [HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend](/quest/m0/vango-cache/remote-hub-and-s3.md) - provides the local and remote `vangod` CAS for per-target test verdict caching

## Related

- [Linux Landlock sandbox, deterministic preload, and foreign runners in vango test](/quest/m1/vango/test-sandbox-and-preload.md) - completes `swole test` retirement
- [Eliminate duplicate lib and bin test compilation in vango](/quest/m2/vango-dedup-lib-test.md) - runs dual-entry bins and overlay targets through this launch table
- [Per-test affected selection in vango test](/quest/m2/vango-affected-tests.md) - filters inner-loop test runs over this runner
