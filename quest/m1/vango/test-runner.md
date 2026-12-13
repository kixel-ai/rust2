# [M] Core vango test runner and launch-table dispatch

## Goal

`vango test` executes compiled test targets through [the launch table](/vango/README.md#build-with-vango) at `<profile>/vango-tests.json` (`<triple>/<profile>/vango-tests.json` with `--target`; inside [Vango’s canonical Linux mount namespace](/vango/README.md#build-with-vango) when compiled there) with parallel sharded `--test-threads=1` batches, Cargo-compatible per-target output, per-test `--timeout` bounds (cleaning up descendants) and solo-retry, distinct handling for `harness = false` custom harnesses and doctests, Cargo's default compiler and warning settings with opt-in `--clippy` and `--deny-warnings`, and JUnit XML output, establishing the `quest test` boundary ahead of sandboxing, preload, per-target `vangod` verdict caching, and foreign runners in [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md).

Non-goals: per-target `vangod` verdict caching, Linux Landlock sandboxing, deterministic clock/RNG/sleep-abort preload, and foreign target runners (owned by [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md)); dual-entry `bin` targets; moving `swole`'s `sim`/`quick`/`bench` harness into `vango`; introducing per-repo test config files; or duplicating `quest test`'s polyglot task orchestration.

## Plan

Decided 2026-12-09 and 2026-12-10 (maintainer, `/quest-plan`): ✅ fold `swole test` into `vango test` ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)), split into core launch-table runner here (`[M]`) plus sandboxing/preload/foreign runners in [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md) (`[M]`), and honor [Vango’s runtime mount contract](/vango/README.md#build-with-vango).

Decided 2026-12-13 (maintainer, `/quest-run`): Use each launch entry's mount metadata for both `--list` discovery and sharded execution. When required, bind the checkout to `/vango/ws` and `<target-dir>/vango` to `/vango/target` for the test and its children (including Node in `nightly/ts/tests/runtime.rs`). This preserves the whole output layout without per-unit mounts.

✅ Decided 2026-12-13 (maintainer, `/quest-run`, delegated recommendation; supersedes default-on Clippy and moves verdict caching out of this quest):
- Keep Cargo's compiler and warning defaults so ordinary tests share build artifacts and keep library overlays; offer explicit `--clippy` and `--deny-warnings` using the existing configuration paths, and preserve explicit release-profile diagnostics (rejected: default-on `clippy-driver` + `warnings = deny`, which silently disables overlays and breaks release tests).
- Keep sharding, launch metadata, mount handling, timeouts, JUnit, and Cargo-compatible output in the core runner, and move per-target `vangod` verdict caching to [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md) where complete effective-environment keys, runtime read tracing, and safe child reaping can be tested together (rejected: storing verdicts for untraced tests or adding unused cache machinery here).

- **Per-target launch dispatch and mounted execution:** consume the launch table with each target package's `current_dir`, `CARGO_MANIFEST_DIR`, and `CARGO_BIN_EXE_*`, applying launch-entry mount metadata for both `--list` discovery and sharded execution (binding the checkout to `/vango/ws` and `<target-dir>/vango` to `/vango/target` for the test and its children when required).
  - merged ELF targets -> their `(target_triple, panic_strategy)` unified binary with `VANGO_TEST_ID=<tid>`;
  - isolated custom-`#[global_allocator]`, `current_exe()`-introspecting, and non-ELF/foreign targets -> their standalone executable;
  - `harness = false` custom harnesses -> run whole without `--list` discovery;
  - doctests -> run bounded and uncached with JUnit reporting.
- **Sharding, Cargo-compatible output, timeouts, and JUnit:** preserve sharded Cargo-format per-target output, startup deadline, and per-`libtest`-case `--timeout` (default `60s`, bounding non-`libtest` executables and doctests whole) with descendant cleanup on timeout, zero retries, solo-retry on batch failure to isolate shared-state leaks, `-p <pkg>` package filters, and JUnit XML (`crate` / `crate::target`).
- **Compiler/warning defaults and `quest test` boundary:** keep Cargo's compiler and warning defaults (sharing build artifacts and preserving library overlays) and preserve explicit release-profile diagnostics; offer opt-in `--clippy` and `--deny-warnings` over the existing configuration paths. `vango test` owns Rust-internal builds and test execution; `quest test` invokes `vango test` as a plain command and owns polyglot non-Rust orchestration.

## Related

- [Linux Landlock sandbox, deterministic preload, per-target vangod verdict cache, and foreign runners in vango test](/quest/m1/vango/test-sandbox-and-preload.md) - adds sandboxing, preload, splice-safe `vangod` verdict caching, and completes `swole test` retirement
- [Measure optimized non-release library test overlays in vango](/quest/m3/vango-dedup-lib-test.md) - measures widening the library test overlay whose targets this runner launches
- [Per-test affected selection in vango test](/quest/m3/vango-affected-tests.md) - filters inner-loop test runs over this runner
