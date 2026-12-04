# [L] Extract stable rust2-ir and narrow nightly rustc_private to rust2-extract

## Goal

Remove `rustc_span::Span` and `rustc_data_structures::stable_hash::StableHasher` from `ffi/src/{ir,abi,lock,reuse,census,help,c,cpp,kotlin,python,swift,go,dart,csharp,web,node,jsi,glue}.rs`, extract a pure stable-Rust `rust2-ir` crate owning only the serializable `api.json` schema (`SourceSpan`, `ir.rs`), diagnostic help (`help.rs`), and the facade's resolved Cargo handoff context (keeping backend-dependent `lock.rs`, `reuse.rs`, and census rendering above the generators to avoid dependency cycles), and isolate all `rustc_private` front-end code (`collect.rs`, `leaf.rs`, `driver.rs`, `merge.rs`, `doc.rs`, and the WASM relinker helper) behind a clean `rust2-extract` boundary without moving the per-language backend files yet.

Non-goals: moving the per-language backend `.rs` files out of `ffi/` (deferred until [std-packages](/quest/m1/ffi-rs/std-packages/README.md) merges so PRs #1307-#1313 avoid file-move conflicts) or changing any generated binding output.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ start `rust2-ir` decoupling immediately while the five open `std-packages` PRs land, so subsequent backend splits are mechanical crate moves on stable Rust.

- Replace `rustc_span::Span` in `ir::Api` with a plain serializable `SourceSpan` (file, byte range, line/col, plus `DUMMY`) and replace `StableHasher` with a deterministic stable-Rust hash (`siphasher` or `xxhash`) matching existing surface/ABI hashes or updating lock hashes cleanly.
- Move ONLY schema and backend-independent data types (`ir.rs`, `help.rs`, and pure IR data helpers) into the new stable crate `rust2-ir` (`cargo check` on stable Rust with zero `rustc_private` dependencies). Keep `lock.rs` (which depends on `Abi` and web's `native_mask`), `reuse.rs` (which depends on glue types), and `census.rs` rendering above the generators so `rust2-ir` never forms a dependency cycle with `rust2-c` or backends.
- Include the facade's Cargo context in the extractor handoff (facade path, `[lib] name`, features, `rust-version`, workspace `[patch]` entries, and resolved dependency specifications, or require the source manifest + lockfile alongside `api.json`) so standalone `--api` backend generators reproduce the exact checked glue manifest and `Cargo.lock`.
- Isolate the `rustc_private` front-end (`collect.rs`, `leaf.rs`, `driver.rs`, `merge.rs`, `doc.rs`, and `wasm.rs`'s `rustc`-dependent Web host import checker and optional caller-sized relinker) behind `rust2-extract`, keeping edits to per-language backend files minimal (only the `Span`/`StableHasher` import swap) until [std-packages](/quest/m1/ffi-rs/std-packages/README.md) merges.
- Verify zero behavior or surface diff across `ffi/fixtures/*` and `ffi/surface/*`, and assert in CI that `rust2-ir` builds on stable Rust.
