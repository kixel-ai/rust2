# [L] Extract stable rust2-c and split C-ABI backends into rust2-cpp, rust2-swift, rust2-go, rust2-dart, and rust2-cs

## Goal

Extract the shared C ABI layout, C header, and C-ABI Rust glue generator (`abi.rs`, `c.rs`, `glue.rs`) into a stable `rust2-c` library crate, and split the C-ABI language backends into standalone stable crates (`rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-dart`, `rust2-cs`), each reading `api.json` via `rust2-ir` and `rust2-c`, owning its own runtime assets and packaging module (split out of `ffi/release/package.py`), and passing the shared differential test suite.

Non-goals: splitting direct-FFI (`rust2-py`/`rust2-kt`) or JS/TS (`rust2-wasm`/`rust2-node`/`rust2-rn`) crates, or changing generated binding APIs.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ split the C-ABI backends onto stable Rust using short names (`rust2-c`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-dart`, `rust2-cs`) after [std-packages](/quest/m1/ffi-rs/std-packages/README.md) and [delete-go-translator](/quest/m0/delete-go-translator.md) land.

- Create a stable workspace (or add to the stable workspace) holding `rust2-c`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-dart`, and `rust2-cs`, all depending on `rust2-ir` and `rust2-c` with zero `rustc_private` dependencies.
- Keep each crate usable both as a library (called by the `rust2-ffi` umbrella CLI) and as a standalone binary (`rust2-go --api api.json --out ...`, etc.).
- Decided 2026-12-05 (maintainer, `/quest-run`): ✅ this quest's first standalone crate decides the file that hands standalone generators the facade's Cargo resolution, `rust2_ir::Cargo` (facade package and features, workspace `[patch]`, resolved dependency keys, `rust-version`), with a real reader, so a standalone `--api` run reproduces the checked glue manifest and `Cargo.lock`; `rust2-extract` passes it only in process today (rejected: a `cargo.json` beside `api.json` now, which nothing would read and whose absolute paths can't be committed; putting it inside `api.json`, which would put host paths into every committed `--baseline`).
- Move each language's runtime files (`std.hpp`, `payload.hpp`, `rt.swift`, `rt.go`, `ffi_cgo.go`, `rt.dart`, `hook.dart`, `rt.cs`) and its packaging logic from `ffi/release/package.py` into the owning crate/package directory.
- Keep `just ci` selecting only the affected language crate on edits and confirm warm single-backend edits compile on stable Rust in seconds instead of rebuilding nightly `rustc_private`.

## Required

- [Delete the parked pure-Go translator](/quest/m0/delete-go-translator.md) - frees the `rust2-go` crate name
- [Per-language std binding packages](/quest/m1/ffi-rs/std-packages/README.md) - avoids file-move conflicts with open PRs #1307-#1313
