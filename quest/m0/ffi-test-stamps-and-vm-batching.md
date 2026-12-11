# [M] Key ffi language steps on emitted outputs and batch foreign VM launches

## Goal

Stop single-backend edits in `ffi/src/` from invalidating all 87 `Step` stamps across all 10 languages in `ffi/tests/fixtures.rs`, and cut cold JVM / Dart VM / .NET / Node / Python startup overhead 3-5x by batching non-aborting test sub-cases into one runtime invocation per language.

Non-goals: splitting `ffi/src/` into per-language stable crates (owned by [ffi-split](/quest/m1/ffi-split/README.md)), building a persistent cross-worktree foreign compiler daemon (owned by [vango/foreign-actions](/quest/m1/vango/foreign-actions.md)), or combining deliberately aborting/crashing negative cases into a shared process.

## Plan

In merge-queue runs ([48648762191](https://github.com/kixel-ai/rust2/actions/runs/48648762191), [48395292694](https://github.com/kixel-ai/rust2/actions/runs/48395292694)), `rust2-ffi::fixtures` burned 1,570-4,281 test-slot-seconds because any relink of `rust2-ffi` changes its binary hash in `ffi/tests/fixtures/step.rs` and cascades through `api` and `shapes`, while tests like `api_kotlin` spawn 6+ separate cold JVM processes (`transcript`, `payloads`, `outputs`, `protocol`, `returns`, `Caller`, `bundled_library`, plus `kotlinc`/`javac`).

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Key each language's compile and run `Step` strictly on its own emitted files + glue library artifact (never `CARGO_BIN_EXE_rust2-ffi`'s bytes), and batch non-aborting sub-cases into one JVM / Dart VM / .NET / Node / Python process per language test (rejected: only changing stamp keys while keeping 5-8 cold VM startups per test; deferring until `ffi-split` finishes).

Implementation:
- **Output-content-keyed language steps:**
  - Keep `export()` keyed on `rust2-ffi` + fixture sources (so exports re-run when the exporter changes, writing unchanged files in place without rewriting identical bytes).
  - Audit every downstream compile, lint, and run `Step` in `ffi/tests/fixtures.rs` and `ffi/tests/fixtures/shapes.rs` to ensure none reads `CARGO_BIN_EXE_rust2-ffi` or the whole `out/` directory; each language's steps read only its own emitted subdirectory (`out/kotlin`, `out/swift`, `out/go`, `out/dart`, `out/csharp`, `out/python`, `out/web`, `out/node`, `out/include`), its own glue library artifact, its own test harness source, and its toolchain version.
  - Verify that editing `ffi/src/kotlin.rs` (changing only Kotlin output) replays all 9 other languages' compile and run steps from stamps in milliseconds.
- **Batch non-aborting VM/runtime runs:**
  - In `api_kotlin`, `api_csharp`, `api_dart`, `api_python`, `api_web`, and `api_node`, add a single-process batch mode to the language test driver (`api.kt`, `api.cs`, `api.dart`, `api.py`, `api.ts`, `node.ts`) that executes all non-aborting suites (`transcript`, `payloads`, `outputs`, `returns`, `Caller`, `checks`, `futures`, `owned`, `shared`, and in-process `protocol` scripts) inside one VM startup, printing delimited sections that Rust asserts against native transcripts identically to today.
  - Keep genuinely aborting/crashing cases (Rust panic abort, broken contract `SIGABRT`, finalizer exit-leak tests) in their own isolated child processes.
- **Verify:** measure before/after `just ffi test` CPU-s and wall time on (a) a single-language edit to `ffi/src/kotlin.rs` and (b) a full cold run, confirming zero dropped assertions and byte-identical transcripts.

## Related

- [Split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) - pairs with this by also compiling only the changed language crate on stable Rust
- [Warm foreign compiler daemons and cross-worktree action CAS in vangod](/quest/m1/vango/foreign-actions.md) - promotes these worktree-local `Step` stamps into fleet-wide shared CAS + warm `kotlinc`/Roslyn/Dart daemons
