# [S] Share duplicated exec, linker, rustc, and mount code between vango and vango-shim

## Goal

Eliminate duplicated process execution, `rustc`/`cc` argument parsing, linker invocation, depfile reading, and canonical-mount helpers between `vango/crates/vango/` (`exec.rs`, `link.rs`, `rustc.rs`, `cache.rs`) and `vango/crates/vango-shim/` (`compile.rs`, `link.rs`, `rustc.rs`, `cc.rs`, `depfile.rs`) by extracting one shared internal crate (or shared modules in `vango-cache`), reducing maintenance drift and double-fixes across both binaries.

Non-goals: merging the `vango` and `vango-shim` binaries themselves, changing external CLI flags or cache keys, or blocking `m1` `vango` delivery.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ consolidate duplicated execution/linker/rustc/depfile/mount plumbing between `vango` and `vango-shim` in `m2` once `m1`'s core `vango` features settle.

Implementation:
- Audit overlapping modules across `vango/crates/vango/src/{exec.rs,link.rs,rustc.rs,cache.rs,process.rs}` and `vango/crates/vango-shim/src/{compile.rs,link.rs,rustc.rs,cc.rs,depfile.rs,cache.rs,native.rs}`.
- Extract shared, tested primitives into an internal workspace crate (e.g., `vango/crates/vango-exec` or shared modules in `vango-cache`) covering:
  - `rustc` / `cc` flag parsing, fingerprint normalization, and diagnostic replay,
  - depfile parsing and input-path normalization,
  - linker argument construction and platform quirks, and
  - canonical-mount path remapping and subprocess execution.
- Switch both `vango` and `vango-shim` to the shared helpers with zero behavioral regressions, verified by the full `vango` test suite (`just vango test`).
