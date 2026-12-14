# Split rust2-ffi into stable per-language crates over rust2-ir

## Goal

Extract the remaining nightly `ffi/src/` backends into stable-Rust shared libraries (`rust2-c`, `rust2-js`) and short-named per-language binding crates (`rust2-cpp`, `rust2-py`, `rust2-kt`, `rust2-swift`, `rust2-go`, `rust2-wasm`, `rust2-node`) over the already-extracted `rust2-ir` and `rust2-extract` crates inside the repository, behind a thin `rust2-ffi` umbrella CLI, so 80% of `ffi/` compiles on stable Rust in seconds and each language can evolve independently.

Non-goals: moving language crates into separate Git repositories while `api.json` is `0.x`, porting `ffi/release/package.py` to Rust (owned by [rust2-pack-targets](/quest/m3/repo-restructure/rust2-pack-targets.md)), or duplicating `rust2-std`'s borrow/handle runtime per language.

## Plan

Auditing `ffi/src/` on 2026-12-04 showed that zero of the 10 language backends genuinely depend on `rustc_private`. `ffi/ir/`, `nightly/extract/`, all five `std-packages` PRs (#1307-#1313), `rust2-c`, `rust2-cpp`, `rust2-swift`, `rust2-go` ([#1714](https://github.com/kixel-ai/rust2/pull/1714)), and `rust2-py` / `rust2-kt` ([#1716](https://github.com/kixel-ai/rust2/pull/1716)) have landed; the JS/TS backends (`rust2-js`, `rust2-wasm`, and a rewritten native Node-API C-binding `rust2-node`) and moving the `rust2-ffi` umbrella CLI + `ffi/tests` onto stable remain (while Rust packaging migration from `ffi/release/package.py` is handled separately by [rust2-pack-targets](/quest/m3/repo-restructure/rust2-pack-targets.md)).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`):

- ✅ **Short crate names and `rust2-go` ownership:** use short names (`rust2-py`, `rust2-kt`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-wasm`, `rust2-node`, over `rust2-ir`, `rust2-c`, `rust2-js`, and `rust2-std`), deleting the parked `go/` translator so Go FFI owns `rust2-go` (rejected: renaming `go/` to `rust2-go-trans`; naming Go FFI `rust2-cgo`). C#/Unity, Dart/Flutter, and React Native were cut in delete-unused-ffi-targets.
- ✅ **Separate JS/TS runtime crates (reaffirmed 2026-12-13):** split `rust2-wasm` and `rust2-node` into separate platform crates over `rust2-js` (shared TypeScript surface library) rather than one combined crate, preserving separate platform packagers and rewriting `rust2-node` as a native Node-API C binding separate from Web (rejected: one combined `rust2-js` crate; keeping Web runtime/JS lowering on Node).
- ✅ **Single command & two-step finish (decided 2026-12-13):** only `rust2-ffi` is a command (no standalone per-language executables); extract `rust2-js`, `rust2-wasm`, and native `rust2-node` first in [js-bindings](/quest/m1/ffi-split/js-bindings.md), then move `rust2-ffi` (`ffi/cli/`) and `ffi/tests/` together to the root stable workspace over an internal `rust2-extract` helper binary in [stable-umbrella](/quest/m1/ffi-split/stable-umbrella.md).
- ✅ **Sequencing (amended 2026-12-11 and 2026-12-13):** all five `std-packages` PRs are merged and `std-packages` is retired; start `ffi-split` right after workspace-flip lands (ahead of per-language `ffi-refs`/`ffi-native-surfaces` wiring), applying only path-update edits to `ffi/release/package.py` (plus updating `package.py`'s `rust2_ffi()` invocation in [stable-umbrella](/quest/m1/ffi-split/stable-umbrella.md) once `ffi/Cargo.toml` retires) so legacy std freeze and packaging checks stay green until [rust2-pack-targets](/quest/m3/repo-restructure/rust2-pack-targets.md) ports packaging to Rust right afterward (rejected: waiting until after `ffi-refs`; gating `ffi-split` on `rust2-pack-core`; splitting `package.py` into intermediate Python modules).
- ✅ **In-repo stable workspace first:** keep the split crates in this repository as vertical slices under `ffi/{c,cpp,swift,go,py,kt,js,wasm,node,cli}/` in the flipped root stable workspace (beside `nightly/` for `rust2-extract`) with shared differential fixture tests and a thin `rust2-ffi` umbrella CLI until `api.json` stabilizes past `0.x`.

Decided 2026-12-05 (maintainer, `/quest-run`): ✅ `rust2_ir::SourceSpan` keeps `api.json`'s span format (root, file, byte range, file length) without line/col; a standalone census computes line/col from the file when it needs them (rejected: adding line/col to every span now, a schema change to every `api.json` and baseline ahead of any reader).

## Related

- [Restructure rust2 around a stable root workspace and Rust repo tooling](/quest/m3/repo-restructure/README.md) - provides the flipped stable root workspace, `ffi/pack` Rust packager core, and vertical-slice layout `ffi-split` builds into
- [Ref and RefMut](/quest/m1/ffi-refs/README.md) - benefits from fast stable backend builds once split
