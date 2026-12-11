# Restructure rust2 around a stable root workspace and Rust repo tooling

## Goal

Restructure `rust2` around a stable-by-default root Cargo workspace (isolating `rustc_private` crates in `nightly/`), top-level project directories without a `crates/` wrapper (`ffi/{ir,std,pack,c,cpp,swift,go,py,kt,js,wasm,node,cli,tests}`, `nightly/{driver,extract,ts}`, and top-level `kla/`, `release/`, `vango/`, `xtask/`, `step/`, `bench/`, `nix/`), a shared `step/` test harness, a Rust `xtask` + `rust2-pack` + `oxc` + Rust surface toolchain replacing sub-justfiles and Bash/Python/Babel orchestration glue, and modular `nix/*.nix` generating `mise.windows.toml`, so single-target edits stay fast, cross-platform, and localized.

Non-goals: duplicating `m0` target/driver deletions, duplicating `ffi-split` backend extraction, replacing `sh/dispatch.sh` + `sh/coverage.py` (owned by [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md)), migrating Cargo crate releases onto `rust2-release` (owned by [release-multi-workspace](/quest/m2/release-multi-workspace.md)), folding `kixel-ai/swole` or `rust2-release` into `vango` core, or spinning `kla` / `rust2-release` out to separate repositories now.

## Plan

This epic establishes the repository layout and Rust tooling foundation that [ffi-split](/quest/m1/ffi-split/README.md) builds directly into once the `m0` cuts land:

- Flip the workspace default so the root `Cargo.toml` and `rust-toolchain.toml` are stable Rust and only `rustc_private` crates live under `nightly/`, while keeping `kla/` and `release/` top-level inside the root stable workspace and extracting `step/` (`rust2-step`) to remove cross-project `#[path]` reach-ins.
- Build the shared `ffi/pack/` (`rust2-pack`) core in Rust (including `oxc` replacing `ffi/release/web_abi.mjs` and `@babel/parser`, plus `std.py` freeze/API checks) before `ffi-split` extracts each target crate, so every FFI target lands once in its final vertical-slice layout under `ffi/<target>/` with Rust packaging and Rust surface verification instead of splitting Python scripts only to rewrite them later.
- Consolidate all five sub-justfiles (`ffi/justfile` included) and non-dispatch `sh/*` scripts into top-level `xtask/` (with a thin ~30-line root `justfile` of aliases and unified `.work/moq` checkout management keeping independent `ffi`, `ts`, and `bench/build` pins), split `flake.nix` into `nix/*.nix` modules, and generate `mise.windows.toml` directly from `flake.nix`'s `toolVersions`.

## Related

- [Split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) - builds directly into the flipped stable workspace, vertical `ffi/<target>/` slices, and `ffi/pack` core
- [Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch](/quest/m1/vango/traced-ci-dispatch.md) - retires `sh/dispatch.sh` and `sh/coverage.py`
- [Consolidate benchmark runners into Rust and swole](/quest/m2/bench-consolidate.md) - post-v1 benchmark runner consolidation built on `xtask`
