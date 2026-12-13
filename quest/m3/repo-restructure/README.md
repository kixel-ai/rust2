# Restructure rust2 around a stable root workspace and Rust repo tooling

## Goal

Restructure `rust2` around a stable-by-default root Cargo workspace (isolating `rustc_private` crates in `nightly/`), top-level project directories without a `crates/` wrapper (`ffi/{ir,std,pack,c,cpp,swift,go,py,kt,js,wasm,node,cli,tests}`, `nightly/{driver,extract,ts}`, and top-level `release/`, `vango/`, `xtask/`, `step/`, `bench/`, `nix/`), a shared `step/` test harness, a Rust `xtask` + `rust2-pack` + `oxc` + Rust surface toolchain replacing sub-justfiles and Bash/Python/Babel orchestration glue, and modular `nix/*.nix` generating `mise.windows.toml`, so single-target edits stay fast, cross-platform, and localized.

Non-goals: duplicating `m0` target/driver deletions, duplicating `ffi-split` backend extraction, replacing `sh/dispatch.sh` + `sh/coverage.py` (owned by [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md)), replacing the 73-line `origin/main`-piped `sh/promotion.py` check, migrating Cargo crate releases onto `rust2-release` (owned by [release-multi-workspace](/quest/m2/release-multi-workspace.md)), folding `kixel-ai/swole` or `rust2-release` into `vango` core, or spinning `rust2-release` out to a separate repository now (`kla` moved to [kixel-ai/kla](https://github.com/kixel-ai/kla)).

## Plan

This epic establishes the repository layout and Rust tooling foundation alongside [ffi-split](/quest/m1/ffi-split/README.md) once the `m0` cuts land:

- Flip the workspace default so the root `Cargo.toml` and `rust-toolchain.toml` are stable Rust and only `rustc_private` crates live under `nightly/`, while keeping `release/` top-level inside the root stable workspace and extracting `step/` (`rust2-step`) to remove cross-project `#[path]` reach-ins.
- Gate `ffi-split` only on `workspace-flip` (applying only path-only updates in `ffi/release/package.py` as runtime files move into `ffi/<target>/`), grow the `ffi/pack/` library (which holds `rust2-std`'s freeze and the `oxc` web ABI check), and then plug all 8 per-target Rust packagers and Rust surface checkers into the split `ffi/<target>/` vertical slices with the `rust2-pack` CLI binary wired above the target crates.
- Consolidate the sub-justfiles (`ffi/justfile` included) and `sh/cut.py` into top-level `xtask/` in slices (with `sh/frozen.py` joining `rust2-pack`, `sh/canary.sh` staying standalone for pre-Nix bootstrap, a thin root `justfile` of aliases, unified `.work/moq` checkout management keeping independent `ffi` and `ts` pins, the FFI bench recipes left as scripts for `bench-consolidate`, and `bench/build`'s pin kept in `corpus.toml` until `bench-consolidate`), split `flake.nix` into `nix/*.nix` modules, and generate `mise.windows.toml` directly from `flake.nix`'s `toolVersions`.

## Related

- [Split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) - builds directly into the flipped stable workspace and vertical `ffi/<target>/` slices
- [Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch](/quest/m1/vango/traced-ci-dispatch.md) - retires `sh/dispatch.sh` and `sh/coverage.py`
- [Consolidate benchmark runners into Rust and swole](/quest/m3/bench-consolidate.md) - post-v1 benchmark runner consolidation built on `xtask`
