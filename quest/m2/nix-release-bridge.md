# [L] Bridge Nix release builds and vango to eliminate crate2nix's +50% instruction overhead

## Goal

Eliminate `crate2nix`'s measured +50% retired-instruction overhead over `cargo-mbx` (`14,538G` vs `9,692G` across `clean`, `second-package`, `edit-hub`, and `lock-bump` in [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq)) on `moq`'s Nix release builds (`moq-relay`, `moq-cli`) so Nix release artifacts compile each dependency only to what fat LTO actually consumes and build host tools at `-O0`, while sharing compilation work cleanly across packages and CI.

Non-goals: weakening Nix sandbox reproducibility on published release artifacts without an explicit maintainer decision; replacing `vango`'s dev/test focus in [vango](/quest/m1/vango/README.md).

## Plan

Measured evidence in [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq) (`moq` `011402e`, 2026-10-25/26, billions of retired instructions):

- `crane`: `14,756G` total (`clean` `3,681G`, `second-package` `5,926G`, `edit-hub` `1,365G`, `lock-bump` `3,681G`).
- `crate2nix`: `14,538G` total (`clean` `4,672G`, `second-package` `6,999G`, `edit-hub` `1,509G`, `lock-bump` `1,255G`), +27% over `crane` on `clean` and +50% over `cargo-mbx` overall.
- `crane-mbx`: `9,894G` total (`clean` `3,377G`, `second-package` `3,945G`, `edit-hub` `1,351G`, `lock-bump` `1,123G`).
- `cargo-mbx`: `9,692G` total (`clean` `3,378G`, `second-package` `3,924G`, `edit-hub` `1,276G`, `lock-bump` `1,113G`).

Root cause: `nixpkgs`'s `buildRustCrate` (driven by `crate2nix`) compiles every dependency crate to both native machine code and LLVM bitcode at `-O3` and compiles build scripts and proc-macros at `-O3` inside Nix's sandbox while bypassing `mbx`. Stock Cargo (and `vango`) compiles fat-LTO-only dependencies to bitcode alone (`--emit=metadata` + bitcode, skipping native backend codegen for `.rlib`s only consumed by fat LTO) and compiles host build scripts and proc-macros at `opt-level = 0`.

Implementation once the architecture decision below is settled:

- **If driving Nix release artifacts from `vango` (Recommended):** extend `vango`'s DAG ([graph-and-cache](/quest/m1/vango/graph-and-cache.md)) to emit per-crate Nix derivations (or drive sandboxed release builds matching Cargo's exact bitcode-only LTO flags and `-O0` host build-script/proc-macro profiles) that share compilation units with `mbx` / Nix binary caches, retiring generated `Cargo.nix` files across `moq` and `rust2`.
- **If patching `buildRustCrate` directly:** carry a minimal `buildRustCrate` overlay in `rust2`/`moq` that passes bitcode-only emission flags for dependencies consumed exclusively by fat LTO and compiles host build scripts and proc-macros at `opt-level = 0`, keeping `crate2nix` and the Nix store as the cache layer.
- Re-benchmark the 4 scenarios (`clean`, `second-package`, `edit-hub`, `lock-bump`) in `bench/build/` and confirm total retired instructions match or beat `cargo-mbx` (`<= 9,692G` at equivalent corpus pins) with identical release binary behavior and performance.

## Waiting

- Maintainer: choose the Nix release-build architecture to eliminate `crate2nix`'s measured +50% instruction overhead (`14,538G` vs `9,692G` in `bench/build/README.md`, caused by compiling every dependency to machine code + bitcode at `-O3` and bypassing `mbx`)
  - Drive Nix release artifacts from `vango` + `mbx` (Recommended) - reuses `vango`'s exact Cargo-compatible DAG (bitcode-only LTO deps, `-O0` host tools, proc-macro elision) and retires `crate2nix`/`Cargo.nix` maintenance, at the cost of waiting on `vango`'s core DAG (`quest/m1/vango/graph-and-cache.md`)
  - Patch `buildRustCrate` in `crate2nix` directly - emits bitcode-only for fat-LTO deps and `-O0` for host build scripts/proc-macros inside Nix's sandbox; ships independently of `vango` while keeping `crate2nix`/`Cargo.nix` generation and without sharing cache entries with `mbx`

## Related

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - core `vango` DAG and cache engine that Option 1 builds on
- [Fix profile precedence and panic=abort split in vango](/quest/m1/vango/profiles-and-abort.md) - host vs target optimization profiles in `vango`
- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - parent `vango` epic
