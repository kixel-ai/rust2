# Split rust2-ffi into stable per-language crates over rust2-ir

## Goal

Split the monolithic 58k-LOC nightly `rust2-ffi` crate into a minimal nightly `rustc_private` extractor (`rust2-extract`, emitting `api.json`) plus stable-Rust shared libraries (`rust2-ir`, `rust2-c`, `rust2-js`) and short-named per-language binding crates (`rust2-cpp`, `rust2-py`, `rust2-kt`, `rust2-swift`, `rust2-go`, `rust2-dart`, `rust2-cs`, `rust2-wasm`, `rust2-node`, `rust2-rn`) inside the repository, behind a thin `rust2-ffi` umbrella CLI, so 80% of `ffi/` compiles on stable Rust in seconds and each language can evolve and package independently.

Non-goals: moving language crates into separate Git repositories while `api.json` is `0.x`, duplicating `rust2-std`'s borrow/handle runtime per language, or blocking the five open `std-packages` PRs ([PR #1307](https://github.com/kixel-ai/rust2/pull/1307), [PR #1308](https://github.com/kixel-ai/rust2/pull/1308), [PR #1309](https://github.com/kixel-ai/rust2/pull/1309), [PR #1311](https://github.com/kixel-ai/rust2/pull/1311), [PR #1313](https://github.com/kixel-ai/rust2/pull/1313)).

## Plan

Auditing `ffi/src/` on 2026-12-04 showed that zero of the 10 language backends genuinely depend on `rustc_private`: the only `rustc_*` imports across ~46k LOC of backends, `ir.rs`, `abi.rs`, `glue.rs`, `lock.rs`, and `reuse.rs` are `rustc_span::Span` and `rustc_data_structures::stable_hash::StableHasher`. Keeping them inside one `opt-level = 3` nightly `rustc_private` binary adds ~37 s to every backend edit, couples all 10 languages to 6-week nightly bumps, and forces one 5.5k-LOC `ffi/release/package.py` monolith.

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`):

- ✅ **Short crate names and `rust2-go` ownership:** use short names (`rust2-py`, `rust2-kt`, `rust2-cs`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-dart`, `rust2-wasm`, `rust2-node`, `rust2-rn`, over `rust2-ir`, `rust2-c`, `rust2-js`, and `rust2-std`), deleting the parked `go/` translator in [delete-go-translator](/quest/m0/delete-go-translator.md) so Go FFI owns `rust2-go` (rejected: renaming `go/` to `rust2-go-trans`; naming Go FFI `rust2-cgo`).
- ✅ **Separate JS/TS runtime crates:** split `rust2-wasm`, `rust2-node`, and `rust2-rn` into separate crates over a small shared `rust2-js` TypeScript-surface library rather than one combined `rust2-js` package, because Web WASM, Node-API, and React Native JSI have distinct native/C++/WASM glue and toolchains (rejected: one combined `rust2-js` crate).
- ✅ **Sequencing around open PRs:** start `rust2-ir` / `SourceSpan` decoupling immediately while the five open `std-packages` PRs finish, then split the language crates once [std-packages](/quest/m1/ffi-rs/std-packages/README.md) merges so those PRs do not rebase across moved files while [ffi-refs](/quest/m1/ffi-refs/README.md) implementation benefits from stable backend builds (rejected: splitting all backends immediately ahead of open PRs; waiting until after `ffi-refs`).
- ✅ **In-repo stable workspace first:** keep the split crates in this repository (stable workspace beside the minimal nightly extractor workspace) with shared differential fixture tests and a thin `rust2-ffi` umbrella CLI until `api.json` stabilizes past `0.x`.

Decided 2026-12-05 (maintainer, `/quest-run`): ✅ `rust2_ir::SourceSpan` keeps `api.json`'s span format (root, file, byte range, file length) without line/col; a standalone census computes line/col from the file when it needs them (rejected: adding line/col to every span now, a schema change to every `api.json` and baseline ahead of any reader).

## Related

- [Ref and RefMut](/quest/m1/ffi-refs/README.md) - benefits from fast stable backend builds once split
