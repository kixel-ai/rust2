# Split rust2-ffi into stable per-language crates over rust2-ir

## Goal

Extract the remaining nightly `ffi/src/` backends into stable-Rust shared libraries (`rust2-c`, `rust2-js`) and short-named per-language binding crates (`rust2-cpp`, `rust2-py`, `rust2-kt`, `rust2-swift`, `rust2-go`, `rust2-wasm`, `rust2-node`) over the already-extracted `rust2-ir` and `rust2-extract` crates inside the repository, behind a thin `rust2-ffi` umbrella CLI, so 80% of `ffi/` compiles on stable Rust in seconds and each language can evolve independently.

Non-goals: moving language crates into separate Git repositories while `api.json` is `0.x`, porting `ffi/release/package.py` to Rust (owned by [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md)), or duplicating `rust2-std`'s borrow/handle runtime per language.

## Plan

Auditing `ffi/src/` on 2026-12-04 showed that zero of the 10 language backends genuinely depend on `rustc_private`. `ffi/ir/` (3.6k LOC), `ffi/extract/` (10.9k LOC), and all five `std-packages` PRs (#1307-#1313) have already landed; ~50k LOC of backends, `abi.rs`, `glue.rs`, `lock.rs`, and `reuse.rs` remain to split onto stable Rust (while Rust packaging migration from `ffi/release/package.py` is handled separately by [rust2-pack-core](/quest/m1/repo-restructure/rust2-pack-core.md) and [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md)).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`):

- ✅ **Short crate names and `rust2-go` ownership:** use short names (`rust2-py`, `rust2-kt`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-wasm`, `rust2-node`, over `rust2-ir`, `rust2-c`, `rust2-js`, and `rust2-std`), deleting the parked `go/` translator so Go FFI owns `rust2-go` (rejected: renaming `go/` to `rust2-go-trans`; naming Go FFI `rust2-cgo`). C#/Unity, Dart/Flutter, and React Native were cut in [delete-unused-ffi-targets](/quest/m0/delete-unused-ffi-targets.md).
- ✅ **Separate JS/TS runtime crates:** split `rust2-wasm` and `rust2-node` into separate crates over a small shared `rust2-js` TypeScript-surface library rather than one combined `rust2-js` package, because Web WASM and Node-API have distinct glue and toolchains (rejected: one combined `rust2-js` crate).
- ✅ **Sequencing (amended 2026-12-11):** all five `std-packages` PRs are merged and `std-packages` is retired; start `ffi-split` right after [workspace-flip](/quest/m1/repo-restructure/workspace-flip.md) lands (ahead of per-language `ffi-refs`/`ffi-native-surfaces` wiring), applying only path-update edits to `ffi/release/package.py` (including baseline archive path mappings for moved runtime files like `std.hpp`, `std.py`, and `types.kt`) so legacy std freeze and packaging checks stay green until [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md) ports packaging to Rust right afterward (rejected: waiting until after `ffi-refs`; gating `ffi-split` on `rust2-pack-core`; splitting `package.py` into intermediate Python modules).
- ✅ **In-repo stable workspace first:** keep the split crates in this repository as vertical slices under `ffi/{c,cpp,swift,go,py,kt,js,wasm,node,cli}/` in the flipped root stable workspace (beside `nightly/` for `rust2-extract`) with shared differential fixture tests and a thin `rust2-ffi` umbrella CLI until `api.json` stabilizes past `0.x`.

Decided 2026-12-05 (maintainer, `/quest-run`): ✅ `rust2_ir::SourceSpan` keeps `api.json`'s span format (root, file, byte range, file length) without line/col; a standalone census computes line/col from the file when it needs them (rejected: adding line/col to every span now, a schema change to every `api.json` and baseline ahead of any reader).

## Related

- [Restructure rust2 around a stable root workspace and Rust repo tooling](/quest/m1/repo-restructure/README.md) - provides the flipped stable root workspace, `ffi/pack` Rust packager core, and vertical-slice layout `ffi-split` builds into
- [Ref and RefMut](/quest/m1/ffi-refs/README.md) - benefits from fast stable backend builds once split
