# [L] Unify vango and vango-shim on one shared caching and execution core

## Goal

Extract one shared action-key, toolchain-identity, tracing, C/C++ compiler, digest-memoization, and role-socket core used by both `vango` and `vango-shim` so builds run through either tool share 100% of cached Rust actions, closing `vango`'s cross-host cache misses, untraced proc-macro/build-script gaps, missing C/C++ caching, and warm no-op rehash overhead while keeping `vango-shim` slim for stock Cargo workspaces.

Non-goals: retiring `vango-shim` (it continues serving arbitrary/Nix/exotic Cargo repos), reimplementing Cargo's version solver, or modifying the `vangod` wire protocol beyond existing v2 fields.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ unify the caching/execution core across `vango` and `vango-shim`, keeping a slim `vango-shim` for Cargo builds and focusing `vango` on DAG/test/splicing/foreign-actions (rejected: committing to `vango` replacing Cargo everywhere and freezing `vango-shim`; keeping both drivers separate with 0% cache sharing).

- **Split crate responsibilities cleanly:** separate `vango-cache`'s pure CAS/daemon/protocol core from OS process isolation/tracing (`trace`, `mounts`, `timed`) and the shared Rust execution/keying layer so [foreign-actions](/quest/m1/vango/foreign-actions.md) and both Rust drivers build on clean boundaries.
- **Canonical shared key & toolchain identity:**
  - Replace `vango`'s `vango-invocation-v3` (which hashes literal `sysroot` paths in `exec.rs:244-246`, omits a `cargo:` root in `cache.rs:345-352`, and leaves registry sources and `-L native=<OUT_DIR>` unnormalized) with one shared key format and content-hashed toolchain identity (`rustc`, chained wrappers, `librustc_driver`, target stdlib) used identically by `vango` and `vango-shim`.
- **Shared caching & execution primitives in `vango`:**
  - Discover Linux `/run/vango/<role>.sock` system role sockets and multi-namespace read chains identically to `vango-shim` (removing `vango/src/cache.rs:57-61`'s `Namespace::Local`-only hardcoding).
  - Share `state.rs`'s lockless mtime+size file-digest memo (eliminating `vango`'s full BLAKE3 rehash of every input and output `.rlib`/binary on warm no-op builds) and cold-dependency `Client::claim` deduplication.
  - Share `vango-shim`'s seccomp compile/build-script read tracing, multi-OS linker depfile collection, build-script `CC`/`CXX`/`CFLAGS`/`PKG_CONFIG_PATH` keying, and C/C++ compiler caching/brokering (`cc.rs`, `cc/broker.rs`).
- **Verify & benchmark:**
  - Add differential cross-driver integration tests confirming a cold build via `vango-shim` (Cargo) restores 100% of matching library/dependency/script actions in `vango` (and vice versa) across different worktrees and `CARGO_HOME` paths.
  - Record before/after warm no-op wall time, instructions, and cross-driver hit rate on `moq` and `rust2` in [bench/build/README.md](/bench/build/README.md).

## Required

- [Harden vangod namespace isolation, OIDC policy, and trace/report soundness](/quest/m0/vango-cache/security-and-namespaces.md) - settles shared role/read-namespace semantics and seccomp mutation rules first
- [Remove hardcoded rustdoc 1.98.1 HTML caching from vango-shim](/quest/m0/vango-cache/drop-rustdoc-html.md) - trims `vango-shim` before extracting the shared execution core
