# [M] Cross-worktree foreign-action CAS in vangod

## Goal

Extend `vangod` and `vango` with a generic foreign-action CAS subsystem that caches non-Rust compiles, links, lints, and test verdicts (`kotlinc`, `javac`, `swiftc`, `go`, `cc`/`c++`, `tsc`, `esbuild`, `mypy`, `pyright`) in `vangod`'s trust-isolated BLAKE3 CAS across worktrees and CI runners, promoting worktree-local `Step` stamps in `step/` (`rust2-step`, used by `ffi` tests and `nightly/ts/tests/fixtures.rs`) into fleet-wide CAS hits while keeping local stamps as the offline/unmanaged fallback.

Non-goals: resident persistent JVM/Node compiler daemons (split to [vango-warm-workers](/quest/m3/vango-warm-workers.md) pending post-CAS hit-rate measurements), building a separate standalone daemon apart from `vangod`, deleting the offline local `Step` fallback when `vangod` is absent, sharing action mappings across trust/visibility boundaries, replacing `quest test`'s top-level polyglot workflow orchestration, or caching actions whose runtime inputs cannot be hashed/traced soundly.

## Plan

Even once `vango-cache` caches Rust compiles cleanly, `rust2-ffi` and `rust2-ts` tests keep `Step` stamps private to each worktree's `target/tmp`, forcing fresh worktrees and merge-queue runners to rebuild `swift-collections`, `Rust2Std.swiftmodule`, `api` foreign bindings, and `shapes` builds from scratch.

Decided 2026-12-10 and amended 2026-12-12 (maintainer `/quest-plan`, tightened in PR review):
- ✅ Integrate `vango-foreign` directly into `vangod` / `vango` as a foreign-action CAS subsystem sharing `/run/vango/*.sock`, the refcounted BLAKE3 CAS, remote hub/S3, and `SO_PEERCRED` trust tiers (rejected: a separate standalone `polybuild` daemon/crate duplicating IPC, CAS, refcounting, and remote sync; letting agent writes reach merge-queue/release namespaces).
- ✅ Split resident persistent JVM/Node compiler workers out to [vango-warm-workers](/quest/m3/vango-warm-workers.md) in `m3` so `m1` lands the simple, high-leverage cross-worktree action CAS first and measures real CAS miss rates before taking on resident daemon lifecycle and isolation complexity (rejected: shipping CAS and resident JVM/Node daemons in one `[L]` PR).

Implementation:
- **Generic foreign action CAS protocol in `vangod`:**
  - Expose a `vango exec --inputs ... --outputs ... -- <cmd>` / library API backed by `vangod`'s `ActionResult` store: keys each action on canonicalized args, toolchain identity/version, filtered env, and content digests of declared/traced input files (with Linux read-tracing verification via `vango-cache`'s tracer), storing and restoring output files/trees via reflink/hardlink plus stdout/stderr/exit status.
  - Strictly obey [the local cache](/vango/README.md) and [the remote cache](/vango/README.md#remote-cache) trust tiers: agent/dev sessions share within their own namespace and may read from `trusted-ci` (`main`/`release` merge-queue runs), while `trusted-ci` never reads action mappings or verdicts written by agent/dev sessions. Within each tier, `swift-collections`, `Rust2Std.swiftmodule`, `api` foreign bindings, and `shapes` builds are shared across worktrees and runners.
- **Adopt in `rust2`:**
  - Back `step/` (`rust2-step`, used by `ffi` tests and `nightly/ts/tests/fixtures.rs`) `Step` checks with `vango` foreign actions when `vangod` is active, keeping local stamp files as the offline/unmanaged fallback.
  - Measure cold-worktree and merge-queue `just ffi test` and `just ts test` CPU and CAS miss rates before and after (establishing whether [vango-warm-workers](/quest/m3/vango-warm-workers.md) is still needed), plus verify trust-tier isolation boundaries with adversarial tests.

## Required

- [Linux Landlock sandbox, deterministic preload, per-target vangod verdict cache, and foreign runners in vango test](/quest/m1/vango/test-sandbox-and-preload.md) - establishes the verdict-caching contract and traced input-set schema in `vangod`

## Related

- [Principal-isolated warm foreign compiler workers in vangod](/quest/m3/vango-warm-workers.md) - deferred resident JVM/Node compiler daemons gated on post-CAS miss rates
