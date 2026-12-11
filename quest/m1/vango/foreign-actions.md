# [L] Warm foreign compiler daemons and cross-worktree action CAS in vangod

## Goal

Extend `vangod` and `vango` with a foreign-action subsystem that caches non-Rust compiles, links, lints, and test verdicts (`kotlinc`, `javac`, `swiftc`, `csc.dll`, `dart`, `go`, `cc`/`c++`, `tsc`, `esbuild`, `mypy`, `pyright`) in `vangod`'s shared BLAKE3 CAS across worktrees and CI runners, backed by warm persistent compiler daemons (`kotlin-compiler-daemon`, Roslyn `VBCSCompiler`, Dart analyzer/frontend server, TypeScript/Node workers), retiring worktree-local `Step` stamp files in `ffi/tests/fixtures/step.rs` and `ts/tests/fixtures.rs`.

Non-goals: building a separate standalone daemon apart from `vangod`, replacing `quest test`'s top-level polyglot workflow orchestration, or caching actions whose runtime inputs cannot be hashed/traced soundly.

## Plan

Even once `vango-cache` caches Rust compiles cleanly, `rust2-ffi` and `rust2-ts` tests spend hundreds of CPU-seconds per run cold-starting heavy VM compilers (`kotlinc` + 2 GiB JVM heap, `javac`, Roslyn `csc.dll`, Dart analyzer + `gen_kernel_aot`, `swiftc`, `go` cgo, `mypy`/`pyright`) and keeping `Step` stamps private to each worktree's `target/tmp` so fresh worktrees and merge-queue runners rebuild everything from scratch.

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Integrate `vango-foreign` directly into `vangod` / `vango` as a foreign-action and warm-compiler subsystem sharing `/run/vango/*.sock`, the refcounted BLAKE3 CAS, remote hub/S3, and `SO_PEERCRED` trust tiers (rejected: a separate standalone `polybuild` daemon/crate duplicating IPC, CAS, refcounting, and remote sync).

Implementation:
- **Generic foreign action CAS protocol in `vangod`:**
  - Expose a `vango exec --inputs ... --outputs ... -- <cmd>` / library API backed by `vangod`'s `ActionResult` store: keys each action on canonicalized args, toolchain identity/version, filtered env, and content digests of declared/traced input files (with Linux read-tracing verification via `vango-cache`'s tracer), storing and restoring output files/trees via reflink/hardlink plus stdout/stderr/exit status.
  - Propagate foreign action outputs through `vangod`'s Tier 1 HTTP/2 tailnet hub and Tier 2 S3/R2/B2 backend so `swift-collections`, `Rust2Std.swiftmodule`, `Rust2.Std.dll`, `api` foreign bindings, and `shapes` builds are shared across every agent worktree and merge-queue runner.
- **Warm persistent compiler workers managed by `vangod`:**
  - Manage idle-evicted, memory-bounded per-toolchain resident workers behind `vangod`:
    - Kotlin: persistent `kotlin-compiler-daemon` / resident `K2JVMCompiler` JVM (eliminating 10-30s cold JVM + compiler warmup per `kotlinc` call).
    - C#: Roslyn `VBCSCompiler` shared compilation server (`/shared`).
    - Dart: persistent Dart analyzer / frontend server for `dart analyze` + kernel compilation.
    - TypeScript / JS: persistent worker pool for `tsc` / Node differential harnesses where single-process execution applies.
  - Ensure strict isolation between compilations (clean classpaths/temp dirs, deterministic outputs, automatic restart on crash or memory ceiling, graceful shutdown on daemon stop).
- **Adopt in `rust2`:**
  - Replace worktree-local `Step` stamp files in `ffi/tests/fixtures/step.rs` and `ts/tests/fixtures.rs` with `vango` foreign actions when `vangod` is active (falling back to local stamps when offline/unmanaged), measuring cold-worktree and merge-queue `just ffi test` and `just ts test` CPU before and after.

## Required

- [HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend](/quest/m0/vango-cache/remote-hub-and-s3.md) - provides the shared local/remote CAS and trust-tier protocol
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - establishes the verdict-caching contract and traced input-set schema in `vangod`

## Related

- [Key ffi language steps on emitted outputs and batch foreign VM launches](/quest/m0/ffi-test-stamps-and-vm-batching.md) - immediate local `Step` decoupling and VM batching ahead of `vangod`
- [Cache ts fixture steps, drop duplicate tsc, and batch Node differential runs](/quest/m0/ts-test-caching-and-batching.md) - immediate local `ts` `Step` caching ahead of `vangod`
