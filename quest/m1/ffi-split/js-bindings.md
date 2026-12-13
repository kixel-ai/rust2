# [L] Split JS/TS FFI backends into stable rust2-wasm and rust2-node over rust2-js

## Goal

Extract the shared TypeScript surface generator (`ffi/src/web.rs` shared TS logic, `ffi/src/js.rs`, `@rust2/std` helpers) into a stable `rust2-js` library crate, split Web WASM and Node-API into separate stable crates (`rust2-wasm`, `rust2-node`), require the post-generation Web host import check on both umbrella and standalone `rust2-wasm` CLI paths, and reduce `rust2-ffi` to a thin umbrella CLI orchestrating `rust2-extract`, backend-level `lock.rs`/`reuse.rs`, and the selected per-language crates once all other backend splits have landed.

Non-goals: merging `rust2-ts` with `rust2-wasm` (they remain separate binaries sharing `@rust2/std`), migrating or deleting `ffi/release/package.py` / `central.sh` (owned by [rust2-pack-targets](/quest/m3/repo-restructure/rust2-pack-targets.md)), or changing the generated TypeScript API surface.

## Plan

Decided 2026-12-04 and amended 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ split into separate `rust2-wasm` and `rust2-node` crates over a small shared `rust2-js` library (React Native was cut in delete-unused-ffi-targets; rejected: one combined `rust2-js` package).
Amended 2026-12-11 (maintainer, `/quest-plan` and PR #1602 review in `rust2`): ✅ place `ffi/js/`, `ffi/wasm/`, `ffi/node/`, and the thin `ffi/cli/` umbrella in the root stable workspace and retire `ffi/src/`, making only path-only updates in `ffi/release/package.py` for any moved runtime files while leaving `package.py`, `test_package.py`, `central.sh`, and `consume-swift.sh` in place until [rust2-pack-targets](/quest/m3/repo-restructure/rust2-pack-targets.md) ports all 8 packagers and migrates their callers (`.github/workflows/bindings.yml`, `.github/workflows/std.yml`, `ffi/tests/fixtures.rs`).

- `ffi/js` (`rust2-js`) owns shared TypeScript type/signature emission over `rust2-ir` and `@rust2/std`.
- `ffi/wasm` (`rust2-wasm`) owns Web/WASM binding + `wasm32-wasip1` glue generation (`ffi/runtime/rt.ts`, `ffi/runtime/web.rs` runtime glue, and Web tests). Give `nightly/extract` (`rust2-extract`) a post-generation Web host import checker entry point (wrapping `nightly/extract/src/wasm.rs`'s `rustc_driver` MIR walker, which takes the host's allowlist from rust2-ffi's `Backend` in process today, so unsupported imports like `std::fs::metadata` fail at their Rust span as in `ffi/fixtures/lacks`), passing the generated Web runtime's supported WASI import allowlist into `rust2-extract` on every check so mixed `rust2-extract`/`rust2-wasm` versions can never accept an import the emitted runtime lacks. Invoke that nightly helper unconditionally from both the umbrella `rust2-ffi` path and standalone `rust2-wasm` invocations, keeping `rust2-wasm` itself on stable Rust.
- `ffi/node` (`rust2-node`) owns Node-API glue + `rt.node.ts` + Node tests on stable Rust.
- Narrow `sh/dispatch.sh`'s `interop` module (`rust2-ts`'s `flate` test, which builds rust2-ffi and so reads all of `ffi/` today) to the inputs of the `rust2-wasm` build it then runs, re-derived from `sh/coverage.py interop`.
- Decided 2026-12-12 (maintainer, PR #1673 in `rust2`): ✅ this quest owns the extract-to-umbrella handoff, which the C-ABI split dropped along with its standalone per-language binaries and the `rust2_ir::Cargo` handoff file: the stable umbrella is the real reader and already holds the facade's `[patch]`, crates, and package in process. Any standalone per-language binary must first define what it writes and prunes, the glue manifest's version hash, `exports.txt`, the names table, the reuse record, and how refusals keep source spans on stable.
- Once `cpp-swift-go`, `direct-bindings`, and this quest all land, turn `ffi/cli` (`rust2-ffi`) into a thin stable umbrella CLI (keeping `lock.rs` and `reuse.rs` above the generators and invoking `nightly/extract` for extraction/WASI checks so existing `rust2-ffi --out ...` and `--baseline` workflows stay unchanged, and moving `ffi/tests` out of `nightly/Cargo.toml` into root stable `ffi/tests`), and delete the remaining monolith code in `ffi/src/`.

## Required

- [Split C-ABI backends into stable rust2-cpp, rust2-swift, and rust2-go](/quest/m1/ffi-split/cpp-swift-go.md) - moves the last C-ABI backends out of `ffi/src/` before it retires
- [Split direct-FFI backends into stable rust2-py and rust2-kt crates](/quest/m1/ffi-split/direct-bindings.md) - ensures Python and Kotlin are extracted before retiring `ffi/src/`
