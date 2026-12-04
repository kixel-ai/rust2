# [L] Extract stable rust2-ir and narrow nightly rustc_private to rust2-extract

## Goal

Remove `rustc_span::Span` and `rustc_data_structures::stable_hash::StableHasher` from `ffi/src/{ir,abi,lock,reuse,census,help,c,cpp,kotlin,python,swift,go,dart,csharp,web,node,jsi,glue}.rs`, extract a pure stable-Rust `rust2-ir` crate owning the serializable `api.json` schema (`SourceSpan`), lockfile, census, and diagnostics, and isolate all `rustc_private` front-end code (`collect.rs`, `leaf.rs`, `driver.rs`, `merge.rs`, `doc.rs`, and the WASM relinker helper) into a minimal nightly `rust2-extract` crate without moving the per-language backend files yet.

Non-goals: moving the per-language backend `.rs` files out of `ffi/` (deferred until [std-packages](/quest/m1/ffi-rs/std-packages/README.md) merges so PRs #1307-#1313 avoid file-move conflicts) or changing any generated binding output.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ start `rust2-ir` decoupling immediately while the five open `std-packages` PRs land, so subsequent backend splits are mechanical crate moves on stable Rust.

- Replace `rustc_span::Span` in `ir::Api` with a plain serializable `SourceSpan` (file, byte range, line/col, plus `DUMMY`) and replace `StableHasher` with a deterministic stable-Rust hash (`siphasher` or `xxhash`) matching existing surface/ABI hashes or updating lock hashes cleanly.
- Move `ir.rs`, `lock.rs`, `reuse.rs`, `census.rs`, and `help.rs` into a new stable crate `rust2-ir` that compiles cleanly on the repo's stable toolchain (`cargo check` with zero `rustc_private` dependencies).
- Split the `rustc_private` front-end (`collect.rs`, `leaf.rs`, `driver.rs`, `merge.rs`, `doc.rs`, and `wasm.rs`'s `rustc`-dependent relinker) behind a clean `api.json` boundary (`rust2-extract`) so `rust2-ffi` invokes `rust2-extract` -> `rust2_ir::Api` -> backends.
- Verify zero behavior or surface diff across `ffi/fixtures/*` and `ffi/surface/*`, and assert in CI that `rust2-ir` builds on stable Rust.
