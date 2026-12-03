# [M] Unify the nightly driver workspace and retire rust-toolchain symlinks

## Goal

`driver/`, `ts/`, `ffi/`, and `go/` build inside one Cargo workspace on their shared pinned nightly with a single `Cargo.lock`, and every `rust-toolchain.toml` symlink is replaced by an identical tracked file enforced by `just check` so Windows checkouts work without `core.symlinks = true`.

Non-goals: merging the stable-toolchain workspaces (`kla/`, `ffi/runtime/std/`, `release/`) into the nightly workspace, or changing any driver's runtime behavior.

## Plan

Implements the workspace and Windows-toolchain foundation for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Single nightly workspace:** today `driver/Cargo.toml`, `ts/Cargo.toml`, `ffi/Cargo.toml`, and `go/Cargo.toml` are four separate `[workspace]`s pinning the exact same nightly (`nightly-2026-11-12`). Separate workspaces duplicate `serde`, `toml`, and `rust2-driver` builds and lockfiles, and break `rust2-release`'s automatic dependency cascade from `rust2-driver` into `rust2-ts` (and later `rust2-ffi`).
  - Consolidate them under one nightly workspace manifest (while keeping any fixture workspaces that intentionally pin separate lockfiles or toolchains, such as `ts/fixtures/model`, `ts/fixtures/bindgen`, `ts/fixtures/encoder`, and `ffi/runtime/std`, cleanly excluded as today).
  - Preserve per-module build and lint isolation in `justfile`, `ts/justfile`, `ffi/justfile`, `go/justfile`, `driver/justfile`, `sh/dispatch.sh`, `sh/coverage.py`, and `flake.nix` (`packages.ts`, `packages.ffi`, `packages.pub`) so `just ci` still runs only the modules a diff touches and `mbx` cache hit rates do not regress.
  - Keep `ffi`'s `[profile.dev.package.rust2-driver]` / `rust2-ffi` / `loom` and `ts`'s `differential` / `wasm-release` / `wasm-checked` profiles intact without breaking `cargo check`, `cargo clippy`, or `cargo nextest`.
- **Retire `rust-toolchain.toml` symlinks:** `driver/rust-toolchain.toml`, `ffi/rust-toolchain.toml`, and `go/rust-toolchain.toml` currently symlink `../ts/rust-toolchain.toml`, which breaks on Windows runners (including `crabx`'s Windows jobs) when `core.symlinks` is false.
  - Replace the symlinks with identical tracked `rust-toolchain.toml` files (and one at the nightly workspace root if separate).
  - Add a fast check in `just check` failing loudly if any nightly `rust-toolchain.toml` copy drifts from the canonical one, and note it in [nightly-bump](/quest/m0/nightly-bump.md).

Validation: `just ci`, `nix flake check`, and `cargo metadata --locked` on the unified nightly workspace confirming `rust2-driver`, `rust2-ts`, `rust2-ffi`, `rust2-pub`, `rust2-lean`, and `rust2-go` resolve in one workspace graph with zero symlinked `rust-toolchain.toml` files.
