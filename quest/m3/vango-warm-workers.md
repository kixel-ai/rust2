# [M] Principal-isolated warm foreign compiler workers in vangod

## Goal

Add principal-isolated, memory-bounded persistent foreign compiler workers (`kotlin-compiler-daemon` / resident `K2JVMCompiler` JVM and TypeScript/Node workers) managed by `vangod` behind [foreign actions](/vango/README.md#foreign-actions), cutting cold JVM and Node startup cost on foreign-action CAS misses.

Non-goals: sharing warm workers across principals, trust tiers, or repo visibility boundaries, or building this ahead of [foreign actions](/vango/README.md#foreign-actions)'s post-CAS miss measurements.

## Plan

Split from [foreign actions](/vango/README.md#foreign-actions) on 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land the cross-worktree foreign-action BLAKE3 CAS in `m1` first and defer resident JVM/Node worker daemons to `m3` until post-CAS measurements show cold foreign-compiler startup on cache misses still consumes material fleet CPU (rejected: shipping CAS and resident daemons together in `m1`).

Implementation (gated on post-CAS miss measurements):
- **Principal-isolated warm persistent compiler workers managed by `vangod`:**
  - Manage idle-evicted, memory-bounded resident workers keyed by `(principal_uid, trust_tier, visibility_namespace, toolchain_identity)` and spawned with the submitting principal's privileges (never reusing a worker across agent, public CI, or private-repo boundaries, especially for checkout-controlled Node/JS harnesses):
    - Kotlin: persistent `kotlin-compiler-daemon` / resident `K2JVMCompiler` JVM (eliminating 10-30s cold JVM + compiler warmup per `kotlinc` miss).
    - TypeScript / JS: persistent worker pool for `tsc` / Node differential harnesses where single-process execution applies.
  - Enforce clean classpaths/temp dirs, deterministic outputs, automatic restart on crash or memory ceiling, and graceful shutdown on daemon stop.
- **Verification:**
  - Measure CAS-miss `just ffi test` and `just ts test` CPU before and after, and add adversarial tests verifying strict cross-principal and cross-tier worker isolation.

## Required

- [Fleet cutover](/quest/m0/vango-cache/rust2-cutover.md) - measure cold-worktree and queue misses before considering resident workers
- [Remaining foreign actions](/quest/m1/vango/foreign-actions.md) - measure JVM and Node misses after lint and verdict adoption
