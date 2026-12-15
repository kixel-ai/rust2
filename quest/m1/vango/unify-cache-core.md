# [L] Unify vango and vango-shim on one shared caching and execution core

## Goal

Extract one shared caching, toolchain-identity, tracing, linker-depfile, C/C++ compiler, and digest-memoization implementation used by both `vango` and `vango-shim` so `vango` gains reliable `vango`-to-`vango` cross-host cache hits, traced proc-macro/build-script soundness, C/C++ caching, and fast memoized warm no-op builds without duplicating `vango-shim`'s engine, while retaining `vango`'s distinct `-C metadata` and profile defaults and keeping `vango-shim` slim for stock Cargo workspaces.

Non-goals: retiring `vango-shim` (it continues serving arbitrary/Nix/exotic Cargo repos), forcing `vango` to reproduce Cargo's internal `-C metadata` algorithm for cross-driver (`vango` <-> Cargo) artifact sharing, duplicating socket/namespace discovery already moved into `vango-cache` by [security-and-namespaces](/quest/m0/vango-cache/security-and-namespaces.md), or reimplementing Cargo's version solver.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit, amended after `/quest-review` and `/quest-advice`): ✅ unify the caching and execution implementation across `vango` and `vango-shim` and fix `vango`-to-`vango` cross-host hits while keeping `vango`'s distinct `-C metadata` (`exec.rs:1415-1449`) and profile defaults (`profile.rs:291-295`) and keeping a slim `vango-shim` for Cargo builds (rejected: matching Cargo's `-C metadata` hash for cross-driver hits; freezing `vango-shim` and replacing Cargo everywhere; keeping duplicated caching engines).

- **Split crate responsibilities cleanly:** separate `vango-cache`'s pure CAS/daemon/protocol core from OS process isolation/tracing (`trace`, `mounts`, `timed`) and the shared Rust execution/keying layer so [foreign-actions](/quest/m1/vango/foreign-actions.md) and both Rust drivers build on clean boundaries.
- **Portable `vango`-to-`vango` action keys & toolchain identity:**
  - Replace `vango`'s literal `sysroot` path hash (`exec.rs:244-246`) with the shared content-hashed toolchain identity (`rustc`, chained wrappers, `librustc_driver`, target stdlib).
  - Add `cargo:` root normalization and normalize registry source paths and `-L native=<OUT_DIR>` (`vango/src/cache.rs:345-352, 381-399`) so two hosts or worktrees with different `CARGO_HOME` or Nix store paths share `vango` builds cleanly.
- **Shared caching & execution primitives in `vango`:**
  - Share `state.rs`'s lockless mtime+size file-digest memo (eliminating `vango`'s full BLAKE3 rehash of every input and output `.rlib`/binary on warm no-op builds) and cold-dependency `Client::claim` deduplication.
  - Share `vango-shim`'s seccomp compile/build-script read tracing, multi-OS linker depfile collection, build-script `CC`/`CXX`/`CFLAGS`/`PKG_CONFIG_PATH` keying, and C/C++ compiler caching/brokering (`cc.rs`, `cc/broker.rs`).
- **Verify & benchmark:**
  - Add integration tests confirming a cold `vango` build in one checkout/host layout restores 100% of matching actions in a second checkout with different workspace, target, `CARGO_HOME`, and sysroot paths on matching toolchains.
  - Record before/after warm no-op wall time, instructions, and cross-root hit rate on `moq` and `rust2` in [bench/build/README.md](/bench/build/README.md).

## Required

- [Harden vangod namespace isolation, OIDC policy, and trace/report soundness](/quest/m0/vango-cache/security-and-namespaces.md) - centralizes endpoint discovery and namespace selection in `vango-cache` and settles seccomp mutation rules first
