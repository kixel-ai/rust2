# [S] Copy root library outputs to the profile directory in vango

## Goal

`vango build` copies each root library's outputs (`cdylib`, `staticlib`, `dylib`, and `rlib`) from `deps/` to the profile directory under Cargo's unhashed file names, for host builds and for `--target` builds alike (`<target-dir>/vango/<profile>` and `<target-dir>/vango/<triple>/<profile>`), as Cargo's uplift does. Today only Bin and Example roots are copied, so packaging a native or WASI/Android library build (as `moq-dev/moq`'s packaging needs) finds only the hashed file in `deps/`.

## Plan

- Name each copy per platform as Cargo's `TargetInfo::file_types` does: `lib<name>.so`/`.dylib`/`<name>.dll` (plus the `.dll.lib` import library), `lib<name>.a`/`<name>.lib`, and `<name>.wasm` on wasm.
- Prove it with a differential test against `cargo build`'s profile directory listing on the host and on `--target wasm32-wasip1`.

## Related

- [PR #1659](https://github.com/kixel-ai/rust2/pull/1659) - found while adding `--target`; root libraries were never copied on native builds either
