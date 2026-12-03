# [M] Unify the nightly driver workspace and retire rust-toolchain symlinks

## Goal

`driver/`, `ts/`, `ffi/`, and `go/` build inside one Cargo workspace on their shared pinned nightly with a single `Cargo.lock`, and every `rust-toolchain.toml` symlink is replaced by an identical tracked file enforced by `just check` so Windows checkouts work without `core.symlinks = true`.

Non-goals: merging the stable-toolchain workspaces (`kla/`, `ffi/runtime/std/`, `release/`) into the nightly workspace, or changing any driver's runtime behavior.

## Plan

Implements the workspace and Windows-toolchain foundation for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Single nightly workspace:** today `driver/Cargo.toml`, `ts/Cargo.toml`, `ffi/Cargo.toml`, and `go/Cargo.toml` are four separate `[workspace]`s pinning the exact same nightly (`nightly-2026-11-12`). Separate workspaces duplicate `serde`, `toml`, and `rust2-driver` builds and lockfiles, and break `rust2-release`'s automatic dependency cascade from `rust2-driver` into `rust2-ts` (and later `rust2-ffi`).
  - Consolidate them under one nightly workspace manifest (keeping fixture workspaces that intentionally pin separate lockfiles or toolchains, such as `ts/fixtures/model`, `ts/fixtures/bindgen`, and `ts/fixtures/encoder`, cleanly excluded as today).
  - **Extract `rust2-std` (`ffi/runtime/std`) into its own standalone stable workspace:** today `ffi/Cargo.toml` lists `"runtime/std"` in `members`, `ffi/runtime/std/Cargo.toml` inherits `[lints] workspace = true`, and `ffi/Cargo.toml` dev-depends on it by path. Give `ffi/runtime/std` its own `[workspace]`, `[workspace.lints.clippy]`, stable `rust-toolchain.toml` (matching `std.yml`'s stable build and MSRV), and `Cargo.lock`, while keeping `ffi/Cargo.toml`'s path dev-dependency working cleanly. Update `ffi/release/std.py` so its checkout, merge-base, and registry archive inventories exclude generated files (`Cargo.lock`, `target/`) consistently, and bump `rust2-std`'s patch version for the changed manifest and toolchain file so `just ci` and `std.yml` stay green. That prevents `rust2-std` from being pulled onto the nightly toolchain and makes it a clean standalone input for `rust2-release`.
  - **Resolve duplicate fixture crate names:** `ffi/fixtures/reject/Cargo.toml` and `ts/fixtures/reject/Cargo.toml` both declare `name = "reject-fixture"`, which Cargo refuses inside one workspace. Rename one of them (e.g. `ffi-reject-fixture` or `ts-reject-fixture`) and update tests and justfile recipes that reference it.
  - Preserve per-module build and lint isolation in `justfile`, `ts/justfile`, `ffi/justfile`, `go/justfile`, `driver/justfile`, `sh/dispatch.sh`, `sh/coverage.py`, and `flake.nix` (`packages.ts`, `packages.ffi`, `packages.pub`) so `just ci` still runs only the modules a diff touches and `mbx` cache hit rates do not regress.
  - Keep `ffi`'s `[profile.dev.package.rust2-driver]` / `rust2-ffi` / `loom` and `ts`'s `differential` / `wasm-release` / `wasm-checked` profiles intact without breaking `cargo check`, `cargo clippy`, or `cargo nextest`.
- **Retire `rust-toolchain.toml` symlinks and update all pin consumers:** `driver/rust-toolchain.toml`, `ffi/rust-toolchain.toml`, and `go/rust-toolchain.toml` currently symlink `../ts/rust-toolchain.toml`, which breaks on Windows runners (including `crabx`'s Windows jobs) when `core.symlinks` is false.
  - Replace the symlinks with identical tracked `rust-toolchain.toml` files (and one at the nightly workspace root if separate).
  - Update `sh/canary.sh` to rewrite every tracked nightly `rust-toolchain.toml` copy (not just `ts/rust-toolchain.toml`), keep `flake.nix` pointing at the canonical file, remove now-unneeded Windows `core.symlinks` workarounds in `.github/workflows/nightly.yml` and `.github/workflows/bindings.yml` where only toolchain symlinks required them, and update [nightly-bump](/quest/m0/nightly-bump.md) immediately in this PR.
  - Add a fast check in `just check` failing loudly if any nightly `rust-toolchain.toml` copy drifts from the canonical one.

Validation: `just ci`, `nix flake check`, and `cargo metadata --locked` on the unified nightly workspace confirming `rust2-driver`, `rust2-ts`, `rust2-ffi`, `rust2-pub`, `rust2-lean`, and `rust2-go` resolve in one workspace graph with zero symlinked `rust-toolchain.toml` files.
