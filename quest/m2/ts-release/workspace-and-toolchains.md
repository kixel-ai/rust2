# [M] Unify the nightly driver workspace

## Goal

`driver/`, `ts/`, `ffi/`, and `go/` build inside one Cargo workspace on their shared pinned nightly with a single `Cargo.lock`.

Non-goals: merging the stable-toolchain workspaces (`kla/`, `ffi/runtime/std/`, `release/`) into the nightly workspace, or changing any driver's runtime behavior.

## Plan

Implements the workspace and Windows-toolchain foundation for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Single nightly workspace:** today `driver/Cargo.toml`, `ts/Cargo.toml`, `ffi/Cargo.toml`, and `go/Cargo.toml` are four separate `[workspace]`s pinning the exact same nightly (`nightly-2026-11-12`). Separate workspaces duplicate `serde`, `toml`, and `rust2-driver` builds and lockfiles, and break `rust2-release`'s automatic dependency cascade from `rust2-driver` into `rust2-ts` (and later `rust2-ffi`).
  - Consolidate them under one nightly workspace manifest (keeping fixture workspaces that intentionally pin separate lockfiles or toolchains, such as `ts/fixtures/model`, `ts/fixtures/bindgen`, and `ts/fixtures/encoder`, cleanly excluded as today).
  - `rust2-std` (`ffi/runtime/std`) is already its own stable workspace and ffi's reject fixture is `ffi-reject-fixture`, so no package name collides across the four.
  - Preserve per-module build and lint isolation in `justfile`, `ts/justfile`, `ffi/justfile`, `go/justfile`, `driver/justfile`, `sh/dispatch.sh`, `sh/coverage.py`, and `flake.nix` (`packages.ts`, `packages.ffi`, `packages.pub`) so `just ci` still runs only the modules a diff touches and `mbx` cache hit rates do not regress.
  - Keep `ffi`'s `[profile.dev.package.rust2-driver]` / `rust2-ffi` / `loom` and `ts`'s `differential` / `wasm-release` / `wasm-checked` profiles intact without breaking `cargo check`, `cargo clippy`, or `cargo nextest`.
- The `rust-toolchain.toml` symlinks are already tracked copies of `ts/`'s, which the lint module keeps identical and `sh/canary.sh` rewrites together; add the workspace root's copy to both if it gets one.

Validation: `just ci`, `nix flake check`, and `cargo metadata --locked` on the unified nightly workspace confirming `rust2-driver`, `rust2-ts`, `rust2-ffi`, `rust2-pub`, `rust2-lean`, and `rust2-go` resolve in one workspace graph.

## Waiting

- Maintainer: where does the unified nightly workspace's root manifest live? Cargo finds a member's workspace by walking up from it, and rustup picks the toolchain from the nearest `rust-toolchain.toml` to the working directory, so the root's location decides both.
  - Repo root (Recommended) - a virtual `Cargo.toml` at the root with `driver/`, `ts/`, `ffi/`, `go/`, and their fixtures as members, excluding `kla/`, `ffi/runtime/std/`, and the separate-lockfile fixtures; the root `rust-toolchain.toml` becomes a nightly copy and moq's stable pin moves to `kla/rust-toolchain.toml`, which `flake.nix`'s stable `toolchain` then reads. Conventional layout, no per-member pointers; changes what a bare `cargo` at the root runs on.
  - `driver/` as root - `driver/Cargo.toml` lists `../ts`, `../ffi`, `../go`, and their fixtures, and each of those ~110 manifests outside `driver/` sets `package.workspace` back to it; the root stays stable. Keeps the repo toolchain as is, at the cost of a pointer in every fixture manifest and a workspace root nobody would look for.

