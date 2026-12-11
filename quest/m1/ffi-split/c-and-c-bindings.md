# [L] Extract stable rust2-c and split C-ABI backends into rust2-cpp, rust2-swift, and rust2-go

## Goal

Extract the shared C ABI layout, C header, and C-ABI Rust glue generator (`abi.rs`, `c.rs`, `glue.rs`) into a stable `rust2-c` library crate, and split the C-ABI language backends into standalone stable crates (`rust2-cpp`, `rust2-swift`, `rust2-go`), each reading `api.json` via `rust2-ir` and `rust2-c`, owning its own runtime assets and packaging module (split out of `ffi/release/package.py`), and passing the shared differential test suite.

Non-goals: splitting direct-FFI (`rust2-py`/`rust2-kt`) or JS/TS (`rust2-wasm`/`rust2-node`) crates, or changing generated binding APIs.

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ split the C-ABI backends onto stable Rust using short names (`rust2-c`, `rust2-cpp`, `rust2-swift`, `rust2-go`) after [delete-unused-ffi-targets](/quest/m0/delete-unused-ffi-targets.md) removes C# and Dart.
Amended 2026-12-11 (maintainer, `/quest-plan` in `rust2`): ✅ gate behind [workspace-flip](/quest/m1/repo-restructure/workspace-flip.md) and [rust2-pack-core](/quest/m1/repo-restructure/rust2-pack-core.md) so each crate lands directly under `ffi/{c,cpp,swift,go}/` in the root stable workspace as a vertical slice (generator, runtime assets, target tests, `moq` check, and Rust packager over `ffi/pack`, instead of splitting `package.py` into intermediate Python modules).

- Add `ffi/c` (`rust2-c`), `ffi/cpp` (`rust2-cpp`), `ffi/swift` (`rust2-swift`), and `ffi/go` (`rust2-go`) directly to the root stable workspace, all depending on `rust2-ir`, `rust2-c`, and `rust2-pack` with zero `rustc_private` dependencies.
- Keep each crate usable both as a library (called by the `rust2-ffi` umbrella CLI) and as a standalone binary (`rust2-go --api api.json --out ...`, etc.).
- Decided 2026-12-05 (maintainer, `/quest-run`): ✅ this quest's first standalone crate decides the file that hands standalone generators the facade's Cargo resolution, `rust2_ir::Cargo` (facade package and features, workspace `[patch]`, resolved dependency keys, `rust-version`), with a real reader, so a standalone `--api` run reproduces the checked glue manifest and `Cargo.lock`; `rust2-extract` passes it only in process today (rejected: a `cargo.json` beside `api.json` now, which nothing would read and whose absolute paths can't be committed; putting it inside `api.json`, which would put host paths into every committed `--baseline`).
- Co-locate each language's runtime files (`std.hpp`, `payload.hpp`, `rt.swift`, `rt.go`, `ffi_cgo.go`), language-specific tests, `moq` checks, and Rust packaging implementation (ported from `ffi/release/package.py` onto `ffi/pack`) inside its owning `ffi/<target>/` directory. Keep `ffi/runtime/go/std` at its existing git path (already tagged at `ffi/runtime/go/std/v1.0.0` for `rust2.kixel.ai/std`) or migrate Go std v2 cleanly via `std/v2.html` without breaking the `v1.0.0` tag.
- Keep `just ci` selecting only the affected language crate on edits and confirm warm single-backend edits compile on stable Rust in seconds instead of rebuilding nightly `rustc_private`.

## Required

- [Delete C#/Unity and React Native targets from rust2-ffi](/quest/m0/delete-unused-ffi-targets.md) - removes C# before splitting the remaining C-ABI backends
- [Flip root workspace to stable, isolate nightly/, and extract step/](/quest/m1/repo-restructure/workspace-flip.md) - provides the root stable workspace so new crates land once in their final layout
- [Build stable rust2-pack core and replace web_abi.mjs with oxc](/quest/m1/repo-restructure/rust2-pack-core.md) - provides the shared Rust packaging core these crates implement directly
