# [M] Per-test affected selection in vango test

## Goal

Attack the `test-run` half of inner-loop agent CPU (`281.6 CPU-s` / `774.5G` instructions on `moq`, 43% of warm CI) with opt-in per-test function-entry impact selection (`vango test --affected`) over `vango`'s unified test binary, running only the tests reachable from edited functions during an agent's inner loop while keeping the full suite for pre-merge CI and merge gates.

Non-goals: weakening pre-merge CI coverage (the merge queue and final `just ci` never use `--affected` intra-crate function-entry filtering; they run, or replay a trusted byte-identical verdict for, every test target whose traced inputs changed); requiring per-repo test config files; maintaining a Linux warm resident `dlopen` host (macOS-only AMFI workaround moved to [vango-macos-warm-host](/quest/m3/vango-macos-warm-host.md)).

## Plan

Decided 2026-12-09 and 2026-12-10 (maintainer, `/quest-plan`): ✅ keep `vango test --affected` using `sancov-module` / `trace-pc-guard` bitset indexing, moved to `m2` on 2026-12-10 so optional inner-loop test filtering does not block `m1/vango/` core completion, while macOS-only warm `fork()` + `.dylib` test-host hot-patching stays in `m3` ([vango-macos-warm-host](/quest/m3/vango-macos-warm-host.md)).

- **Lightweight `sancov-module` / `trace-pc-guard` bitset indexing on `main`:**
  - Even with a `<100 ms` compile+splice, running all 6,447 `moq` tests burns `281.6 CPU-s`.
  - Avoid generating 6,447 `.profraw` files. Because `vango test` already controls the unified test binary ([test-linking](/quest/m1/vango/test-linking.md)), build an index pass on `main` using lightweight function-entry instrumentation (`-C passes=sancov-module` with `trace-pc-guard` bitsets) running **one test per worker process** during indexing so multi-threaded `tokio` tests never bleed across per-test bitsets. Have instrumented child processes (such as `CARGO_BIN_EXE_*` integration targets, `current_exe()` self-re-exec tests, and `-Z panic-abort-tests` subprocesses) dump bitsets per PID and merge child PIDs under the parent test ID, or mark subprocess-spawning and abort-lane targets as unfiltered so child-process reachability is never missed.
  - **Keyed by the pristine baseline executable (not the edited binary):** serialize the `(fn_symbol -> [test_id])` inverted index into `vango`'s cache keyed per executable/target by `(base_commit, profile, resolved_features, target_triple, panic_strategy, baseline_binary_digest)` (distinguishing e.g. `moq-net` core-only vs `async` builds and standalone custom-allocator executables). Each target's launch-table entry carries its pristine `baseline_binary_digest` separately from `applied_patch_digests` (and from the edited binary's bytes) so `vango test --affected` looks up coverage against the `main` baseline that the edit is measured against, while still running unfiltered any target lacking a matching `baseline_binary_digest` coverage index.
  - Also evaluate static CGU/callgraph symbol reachability as a zero-instrumentation fallback for crates or targets where `sancov` indexing is unavailable.
- **Query and soundness boundary:**
  - Use `--affected` only for pure function-body edits (from `vango`'s AST diff or dirty CGU symbols): resolve the reverse index from edited function symbols `F` to the subset of tests that hit `F`, plus every newly added or edited `#[test]` item, every test whose traced fixture files changed, and every test target lacking a matching coverage index.
  - **Conservative fallback (including reverse dependencies):** whenever an edit touches a `const`, `static`, global initializer, trait impl, build script, macro, dependency, fixture outside the trace map, or a symbol absent from the inverted index, fall back conservatively to running the owning crate's targets **plus all reverse-dependent workspace test targets** (or the entire workspace whenever the reverse-dependency closure is unknown) and print why.
- **Verification:**
  - Measure recall (zero missed regressions across 20 real historical `moq` bugfix/regression commits) and inner-loop `test-run` retired-instruction savings on single-function `moq-net` edits in [the build-speed benchmark](/bench/build/README.md).

## Hosts

- linux - unified ELF binary `sancov` indexing and `bench/build` perf counters require Linux

## Required

- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - provides the unified test binaries and per-target launch table
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - executes filtered test batches with timeouts and splice-safe caching

## Related

- [Stock-rustc ELF dirty-CGU binary splicing in vango](/quest/m2/vango-elf-splicing.md) - supplies dirty symbol sets and fast binary patching that pair with `--affected`
- [Spike macOS warm test-host fork and tiny dylib hot-patch](/quest/m3/vango-macos-warm-host.md) - deferred macOS-only AMFI launch-overhead follow-up
