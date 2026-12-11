# [M] Port ffi/surface/surface.py to Rust and co-locate target surfaces

## Goal

Replace the 1,113-line Python [ffi/surface/surface.py](/ffi/surface/surface.py) and its test suite with Rust surface extractors and snapshot checkers inside `ffi/pack/` and each vertical FFI target crate (`ffi/{c,cpp,swift,go,py,kt,wasm,node}/`), moving each target's committed surface snapshots into its own directory and deleting `ffi/surface/`.

Non-goals: changing the rendered API surface of any language binding, or weakening verification to inspect only `rust2-ir` instead of the rendered output files.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` in `rust2`):
- ✅ Port `ffi/surface/surface.py` to Rust alongside `rust2-pack` and co-locate each target's surface snapshots inside its `ffi/<target>/` vertical slice (rejected: keeping `surface.py` in Python; keeping all targets' surfaces in a central `ffi/surface/` directory).

Implementation:
- Preserve rendered-output verification: each target crate parses and summarizes its actual generated output (`.h`, `.hpp`, `.pyi`, `.kt`, `.swift`, `.go`, `.d.ts` using `oxc` for TS/JS and structured Rust parsers for the others), keeping the same signal against codegen formatting and emission bugs.
- Co-locate snapshots under `ffi/<target>/surface/` (`std`, `api`, `moq`, and `moq-web` for `ffi/wasm/`) so a single-language edit touches only `ffi/<target>/`.
- Wire `surface --check` and `UPDATE_EXPECT=1` snapshot updates through the CLI above the target crates (`ffi/cli` / `ffi/pack-cli`, invoked by `xtask` / `just ci`) over shared helpers in `ffi/pack` (keeping `ffi/pack` acyclic), with Rust unit tests replacing `ffi/surface/test_surface.py`.
- Verify every snapshot compares identically against the existing committed snapshots before deleting `ffi/surface/`.

## Required

- [Split JS/TS FFI backends into stable rust2-wasm and rust2-node over rust2-js](/quest/m1/ffi-split/js-bindings.md) - ensures all 8 vertical FFI target crates exist before moving surfaces into each crate
- [Build stable rust2-pack core and replace web_abi.mjs with oxc](/quest/m1/repo-restructure/rust2-pack-core.md) - provides shared `oxc` and snapshot CLI plumbing
