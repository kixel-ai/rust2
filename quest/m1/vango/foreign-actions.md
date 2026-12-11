# [L] Warm foreign compiler daemons and cross-worktree action CAS in vangod

## Goal

Extend `vangod` and `vango` with a foreign-action subsystem that caches non-Rust compiles, links, lints, and test verdicts (`kotlinc`, `javac`, `swiftc`, `csc.dll`, `dart`, `go`, `cc`/`c++`, `tsc`, `esbuild`, `mypy`, `pyright`) in `vangod`'s trust-isolated BLAKE3 CAS across worktrees and CI runners, backed by principal-isolated warm persistent compiler daemons (`kotlin-compiler-daemon`, Roslyn `VBCSCompiler`, Dart analyzer/frontend server, TypeScript/Node workers), promoting worktree-local `Step` stamps in `ffi/tests/fixtures/step.rs` and `ts/tests/fixtures.rs` into fleet-wide CAS hits while keeping local stamps as the offline/unmanaged fallback.

Non-goals: building a separate standalone daemon apart from `vangod`, deleting the offline local `Step` fallback when `vangod` is absent, sharing warm workers or action mappings across trust/visibility boundaries, replacing `quest test`'s top-level polyglot workflow orchestration, or caching actions whose runtime inputs cannot be hashed/traced soundly.

## Plan

Even once `vango-cache` caches Rust compiles cleanly, `rust2-ffi` and `rust2-ts` tests spend hundreds of CPU-seconds per run cold-starting heavy VM compilers (`kotlinc` + 2 GiB JVM heap, `javac`, Roslyn `csc.dll`, Dart analyzer + `gen_kernel_aot`, `swiftc`, `go` cgo, `mypy`/`pyright`) and keeping `Step` stamps private to each worktree's `target/tmp` so fresh worktrees and merge-queue runners rebuild everything from scratch.

Decided 2026-12-10 (maintainer `/quest-plan`, tightened in PR review):
- ✅ Integrate `vango-foreign` directly into `vangod` / `vango` as a foreign-action and warm-compiler subsystem sharing `/run/vango/*.sock`, the refcounted BLAKE3 CAS, remote hub/S3, and `SO_PEERCRED` trust tiers, with warm workers strictly partitioned by submitting principal and trust/visibility namespace (rejected: a separate standalone `polybuild` daemon/crate duplicating IPC, CAS, refcounting, and remote sync; sharing warm compiler/Node workers across callers or letting agent writes reach merge-queue/release namespaces).

Implementation:
- **Generic foreign action CAS protocol in `vangod`:**
  - Expose a `vango exec --inputs ... --outputs ... -- <cmd>` / library API backed by `vangod`'s `ActionResult` store: keys each action on canonicalized args, toolchain identity/version, filtered env, and content digests of declared/traced input files (with Linux read-tracing verification via `vango-cache`'s tracer), storing and restoring output files/trees via reflink/hardlink plus stdout/stderr/exit status.
  - Strictly obey [daemon-cas](/quest/m0/vango-cache/daemon-cas.md) and [remote-hub-and-s3](/quest/m0/vango-cache/remote-hub-and-s3.md) trust tiers: agent/dev sessions share within their own namespace and may read from `trusted-ci` (`main`/`release` merge-queue runs), while `trusted-ci` never reads action mappings or verdicts written by agent/dev sessions. Within each tier, `swift-collections`, `Rust2Std.swiftmodule`, `Rust2.Std.dll`, `api` foreign bindings, and `shapes` builds are shared across worktrees and runners.
- **Principal-isolated warm persistent compiler workers managed by `vangod`:**
  - Manage idle-evicted, memory-bounded resident workers keyed by `(principal_uid, trust_tier, visibility_namespace, toolchain_identity)` and spawned with the submitting principal's privileges (never reusing a worker across agent, public CI, or private-repo boundaries, especially for checkout-controlled Node/JS harnesses):
    - Kotlin: persistent `kotlin-compiler-daemon` / resident `K2JVMCompiler` JVM (eliminating 10-30s cold JVM + compiler warmup per `kotlinc` call).
    - C#: Roslyn `VBCSCompiler` shared compilation server (`/shared`).
    - Dart: persistent Dart analyzer / frontend server for `dart analyze` + kernel compilation.
    - TypeScript / JS: persistent worker pool for `tsc` / Node differential harnesses where single-process execution applies.
  - Enforce clean classpaths/temp dirs, deterministic outputs, automatic restart on crash or memory ceiling, and graceful shutdown on daemon stop.
- **Adopt in `rust2`:**
  - Back `ffi/tests/fixtures/step.rs` and `ts/tests/fixtures.rs` `Step` checks with `vango` foreign actions when `vangod` is active, keeping local stamp files as the offline/unmanaged fallback.
  - Measure cold-worktree and merge-queue `just ffi test` and `just ts test` CPU before and after, plus verify cross-caller worker isolation and trust-tier boundaries with adversarial tests.

## Required

- [HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend](/quest/m0/vango-cache/remote-hub-and-s3.md) - provides the shared local/remote CAS and trust-tier protocol
- [Cache ts fixture steps and trim redundant ts check work](/quest/m0/ts-test-caching-and-batching.md) - introduces the `ts/tests/fixtures.rs` `Step` stamps that this quest upgrades to `vangod` CAS
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - establishes the verdict-caching contract and traced input-set schema in `vangod`

## Related

- [Audit ffi stamp invalidations and batch compatible foreign VM launches](/quest/m0/ffi-test-stamps-and-vm-batching.md) - immediate local `Step` audit and VM batching ahead of `vangod`
