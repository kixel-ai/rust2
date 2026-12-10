# [L] Fold swole test into vango test

## Goal

`vango test` absorbs `swole test`'s configless deterministic test runner over `vango`'s compiled test targets (parallel sharded `--test-threads=1` batches with per-test `--timeout` bounds, fused `clippy-driver` with `warnings = deny`, hermetic Linux sandboxing and deterministic clock/RNG/sleep-abort preload including native macOS preload checks, Cargo target-runner chaining and `cross --init`, and per-target content-addressed test-result caching over `mbx-cache`), retiring `cargo nextest` and `kixel-ai/swole`'s `quest/m1/test/` epic.

Non-goals: moving `swole`'s `sim`/`quick`/`bench` benchmarking harness into `vango`; introducing per-repo test config files (`.config/nextest.toml`, `vango.toml`); duplicating `quest test`'s polyglot task orchestration (JS/TS/Bun, Nix, Go, C++, repo lints) inside `vango`.

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ fold `swole test` into `vango test` ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)) rather than maintaining a separate Cargo-wrapper test runner in `swole` alongside `vango`.

- **Per-target launch dispatch**: consume the launch table from [single-binary test linking](/quest/m1/vango/test-linking.md) so BOTH test discovery (`--list`) and sharded execution invoke each target's actual owning executable with the target package's `current_dir`, `CARGO_MANIFEST_DIR`, and `CARGO_BIN_EXE_*`. When a binary was compiled inside [seeded-incremental](/quest/m1/vango/seeded-incremental.md)'s canonical Linux mount namespace (embedding `/vango/ws/...` via `env!("CARGO_MANIFEST_DIR")` or `CARGO_TARGET_TMPDIR`), launch the test binary and its child processes (e.g. Node in `ts/tests/runtime.rs`) inside the matching user+mount namespace binding `<worktree> -> /vango/ws` and matching canonical unit output dirs so embedded fixture paths resolve identically at runtime:
  - merged ELF targets → their `(target_triple, panic_strategy)` unified binary with `VANGO_TEST_ID=<tid>`;
  - isolated custom-`#[global_allocator]`, `current_exe()`-introspecting, and non-ELF/foreign targets (Windows, macOS, `wasm32`) → their standalone executable;
  - dual-entry `bin` targets from [dedup-lib-test](/quest/m1/vango/dedup-lib-test.md) (`panic=unwind` lane only; `panic=abort` uses a standalone `bin --test` harness so `libtest`'s `__RUST_TEST_INVOKE` self-re-exec never enters CLI `main()`) → the bin executable with `VANGO_RUN_TESTS=1`, stripped immediately on startup before handing off to `libtest` or `main()` so child processes spawned via `current_exe()` never inherit `VANGO_RUN_TESTS=1`.
- **Per-target cache keys (no whole-binary invalidation, splice-safe)**: in `swole`'s `mbx-cache` action manifest, replace only `binary_hash` with the content hashes of **that specific target's `.rcgu.o` objects, its own transitive `.rlib` dependency closure, every applied splice/overlay object digest from [elf-splicing](/quest/m1/vango/elf-splicing.md) affecting any crate the target links, and every same-package executable supplied via `CARGO_BIN_EXE_*`** (never the hash of the shared workspace unified binary), while retaining `swole`'s remaining cache-key inputs (target env/args, host CPU capabilities, preload digest, batch test list, and traced fixture reads). Bypass test-result caching altogether for any spliced target if its launch-table entry lacks applied patch digests so a Track A/B body edit never replays a stale passing verdict. Editing one crate therefore invalidates only affected targets and integration tests whose spawned `CARGO_BIN_EXE_*` changed, never unrelated cached test targets.
- **Per-test timeouts, sandboxing, macOS preload, and clippy**:
  - Preserve `swole test`'s startup deadline and reset `--timeout` (default `60s`) for each `libtest` case as it starts (bounding non-`libtest` executables whole), zero retries, and solo-retry on batch failure to isolate shared-state leaks.
  - Keep strict Linux namespace/Landlock sandboxing and deterministic RNG/clock/sleep-abort preload on by default (`--no-sandbox`, `--real-time`, `--no-cache` opt-outs). On native macOS, disable only the Linux sandbox and cache reads/writes while retaining native macOS deterministic clock/RNG/sleep preload checks (`swole`'s `macos-preload` contract); disable preload on foreign target runners (`simctl`, `sde`, `qemu`, `wasmtime`, `adb`, `cross --init`).
  - Keep fused `clippy-driver` + `warnings = deny` (`--no-clippy`, `--allow-warnings` opt-outs) on the stock `rustc` path; when [dedup-lib-test](/quest/m1/vango/dedup-lib-test.md)'s custom `rustc_driver` is active, coordinate linting as specified there so warnings are never silently dropped.
- **Interface boundary with `quest test` (`quest.toml`)**: `vango test` and `quest test` compose cleanly without duplicating responsibilities while sharing the same tailnet cache (`mbx-cache` / `kixel.quest` task cache):
  - `vango test` owns Rust-internal compilation, linking, sandboxing, deterministic preload, and per-target Rust ELF/object + traced-fixture test caching over `mbx-cache`. It honors workspace package filters (such as `QUEST_CARGO_PACKAGES` / `-p <pkg>`) and emits standard JUnit XML (and optional Bencher metrics JSON) so outer task runners can consume its results directly.
  - `quest test` (`quest.toml`) owns polyglot task orchestration and content-addressed task caching for JS/TS/Bun, Nix, Go, C++, repo lints, and cross-language integration tasks over the same tailnet/remote cache, invoking `vango test` as the command inside Rust `[tests.<name>]` tasks without inspecting Rust `.rcgu.o`/ELF segments, linking Rust test binaries, or duplicating per-target Rust test caching.
- Verify parity across `vango`'s named consumers (`moq` and `rust2`) before retiring `swole test` (`kixel-ai/swole#294`; `rind` adoption follows once `moq` and `rust2` parity holds).

## Required

- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - produces the per-target launch table, unified/isolated executables, and per-target object/rlib digests

## Related

- [Eliminate duplicate lib and bin test compilation in vango](/quest/m1/vango/dedup-lib-test.md) - runs unit tests from dual-entry binaries and overlay crates through the same launch table
- [Per-test affected selection in vango test](/quest/m1/vango/affected-tests.md) - filters inner-loop test runs to affected tests using `sancov` bitset indexing
