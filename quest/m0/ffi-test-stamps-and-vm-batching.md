# [M] Audit ffi stamp invalidations and batch compatible foreign VM launches

## Goal

Measure and eliminate unintended cross-language `Step` stamp invalidations in `ffi/tests/fixtures.rs` after a single-backend edit, and cut cold JVM / Node / Python startup overhead 3-5x by batching compatible non-aborting test sub-cases into one runtime invocation per language while keeping loader-isolation, aborting, and scheduled protocol tests in their own processes.

Non-goals: splitting `ffi/src/` into per-language stable crates (owned by [ffi-split](/quest/m1/ffi-split/README.md)), building a persistent cross-worktree foreign compiler daemon (owned by [vango/foreign-actions](/quest/m1/vango/foreign-actions.md)), batching protocol scripts out of their `.scheduled()` process-isolated harness, or combining deliberately aborting/crashing negative cases into a shared process.

## Plan

In merge-queue runs ([48648762191](https://github.com/kixel-ai/rust2/actions/runs/48648762191), [48395292694](https://github.com/kixel-ai/rust2/actions/runs/48395292694)), `rust2-ffi::fixtures` burned 1,570-4,281 test-slot-seconds, and tests like `api_kotlin` spawn 6+ separate cold JVM processes (`transcript`, `payloads`, `outputs`, `returns`, `Caller`, `bundled_library`, plus `kotlinc`/`javac`).

Decided 2026-12-10 (maintainer `/quest-plan`, tightened in PR review):
- ✅ Measure actual downstream `Step` misses on a single-backend edit (`ffi/src/kotlin.rs`) and fix only proven leaky inputs rather than blindly rekeying steps that already hit, and batch only sub-cases with compatible startup state into one JVM / Node / Python process while keeping loader-isolation tests (`bundled_library`), aborting negative cases, and `.scheduled()` protocol scripts in separate processes (rejected: keeping 5-8 cold VM startups per test; deferring until `ffi-split` finishes; batching `bundled_library` or protocol scripts into the shared VM).

Implementation:
- **Measure first, then narrow any leaky `Step` inputs:**
  - Instrument `ffi/tests/fixtures/step.rs` on a one-line output-changing edit to `ffi/src/kotlin.rs` (changing `rust2-ffi`'s binary hash and only `out/kotlin/*`) and log which `Step`s miss across the other kept languages (`api_*` and `shapes::gate::*`) and which specific read path changed.
  - Fix any step that misses due to reading the whole `out/` directory, `api.json`, or an unrelated language's files rather than its own emitted subdirectory (`out/<lang>`), glue library artifact, test source, and toolchain version. Leave steps that already hit unchanged.
- **Batch compatible non-aborting VM/runtime sub-cases:**
  - In `api_kotlin`, `api_python`, `api_web`, and `api_node` (skipping C# and Dart, which [delete-unused-ffi-targets](/quest/m0/delete-unused-ffi-targets.md) removes), add a single-process batch mode to the language test driver (`api.kt`, `api.py`, `api.ts`, `node.ts`) that executes compatible non-aborting suites (`transcript`, `payloads`, `outputs`, `returns`, `checks`, `futures`, `owned`, `shared`, and `Caller` where classpath/library-path match) inside one VM startup, printing delimited sections that Rust asserts against native transcripts identically to today.
  - Keep in their own isolated child processes:
    - loader/classpath/exit-cleanup tests (`bundled_library` in `api_kotlin`, which launches without `-Djava.library.path` and verifies temp-library cleanup on JVM exit);
    - deliberately aborting/crashing cases (Rust panic aborts, broken-contract `SIGABRT`, finalizer exit-leak tests);
    - protocol scripts (`ffi/tests/fixtures/protocol.rs:174-228`), preserving their per-script process group, 20-minute deadline, and `.scheduled()` `RUST2_FRESH=1` nightly invalidation.
- **Verify:** measure before/after `just ffi test` CPU-s and wall time on (a) a single-language edit to `ffi/src/kotlin.rs` and (b) a full cold run, confirming zero dropped assertions, preserved `bundled_library` / protocol isolation, and byte-identical transcripts.

## Related

- [Split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) - pairs with this by also compiling only the changed language crate on stable Rust
- [Warm foreign compiler daemons and cross-worktree action CAS in vangod](/quest/m1/vango/foreign-actions.md) - promotes worktree-local `Step` stamps into fleet-wide shared CAS + warm `kotlinc`/Node daemons
