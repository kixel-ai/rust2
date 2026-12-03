# [L] Shared driver launcher, setup subcommand, and user-cached MIR sysroot

## Goal

`rust2-driver` provides a reusable thin-launcher + sibling `*-driver` architecture, an explicit `setup` subcommand, and a shared OS user-cached MIR sysroot, and `rust2-ts` ships as `[[bin]] rust2-ts` (no `librustc_driver` link) plus `[[bin]] rust2-ts-driver` so it runs cleanly outside Nix on Linux, macOS, and Windows.

Non-goals: splitting `rust2-ffi`, `rust2-pub`, or `rust2-lean` into launchers in this PR (only keep the `rust2-driver` API reusable for them), or publishing to crates.io yet.

## Plan

Implements the core packaging split for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Thin launcher + sibling driver split (`rust2-ts` + `rust2-ts-driver`):**
  - Keep the launcher free of `#![feature(rustc_private)]` and `librustc_driver` linkage (e.g. a pure-stable helper module or `rust2-driver` launcher feature/sub-crate without `rustc_private`) so `rust2-ts` always starts even when the pinned nightly is absent or moved.
  - Ship both `rust2-ts` (default binary matching the crate name, which `crabx` invokes automatically) and `rust2-ts-driver` as `[[bin]]` targets in `ts/Cargo.toml`, so `crabx` archives them together and the launcher locates the sibling driver via `current_exe().parent()`.
  - **macOS SIP + `RUSTC_WRAPPER`:** set `RUSTC_WRAPPER` (and `RUSTC` under `Wrap::Workspace`) to the thin launcher `rust2-ts`, not `rust2-ts-driver`. Whenever Cargo invokes the wrapper, the launcher resolves the pinned nightly sysroot, sets `LD_LIBRARY_PATH` (Linux), `DYLD_LIBRARY_PATH` (macOS), or prepends `<sysroot>/bin` to `PATH` (Windows), and `exec`s (Unix) or spawns (Windows) `rust2-ts-driver` directly with no SIP-protected shell in between.
  - **Pin nightly `CARGO`:** `ts/src/cli.rs` relies on `-Zbuild-std` and `CARGO_UNSTABLE_SEPARATE_NIGHTLIES=true`, which fail under a user's default stable `cargo` (today only `flake.nix`'s `wrapProgram --set-default CARGO ...` masks this). Have the `rust2-ts` launcher set `CARGO` to the pinned nightly's `cargo` unless an explicit override (such as Nix's wrapper or `RUST2_CARGO_SHIM` / `mbx`) is active.
  - **Retire build-host rpaths in prebuilt builds:** stop `driver/rpath.rs` from embedding the build machine's absolute sysroot path into release/prebuilt binaries (keep an explicit env override for Nix wrappers so `flake.nix` stays fast and self-contained).
- **Loud toolchain verification + explicit `setup` subcommand:**
  - Embed the pinned nightly channel (`nightly-2026-11-12` read from `rust-toolchain.toml` at build time), required components (`rustc-dev`, `rust-src`; verify in this PR whether `llvm-tools` is actually needed by `rust2-ts` at runtime and drop it from `rust2-ts`'s user requirements if unused), and required target (`wasm32-unknown-unknown`).
  - On a plain run, if the pinned nightly, any required component, or the target is missing from `rustup` (and no explicit Nix sysroot override is set), fail immediately with the exact single copy-pasteable `rustup toolchain install nightly-<date> --component ... --target ...` command (never downloading silently).
  - Add an explicit opt-in `rust2-ts setup` subcommand that runs that `rustup` install command and warms the user-cached MIR sysroot in one step.
- **Shared OS user-cached MIR sysroot (`RUST2_SYSROOT`):**
  - Move MIR sysroot lookup and building into `rust2-driver` (shared by `rust2-ts` and `rust2-ffi`'s `wasm32-wasip1` check).
  - Honor `RUST2_SYSROOT` (with `RUST2_TS_SYSROOT` migrated in `flake.nix`, `ts/`, and `ffi/` in the same PR so there is one env var name).
  - When unset, auto-build std's `.rmeta` (`core,alloc,std,panic_abort`) once per `(rustc_commit, target, profile_hash)` offline from the nightly's vendored `rust-src` into the OS user cache directory (`XDG_CACHE_HOME` / `~/.cache/rust2/sysroot/`, `~/Library/Caches/rust2/sysroot/`, `%LOCALAPPDATA%\rust2\sysroot\`) using atomic temp-dir + rename with `CACHEDIR.TAG` (matching `ts/src/browser.rs`'s pattern) and cross-process locking so concurrent runs do not race.
  - Measure and record the one-time cold MIR sysroot build wall time and cache size in the PR body (confirming the user-cache design beats hosting prebuilt sysroot tarballs).

Tests: unit and integration tests covering (1) launcher invoking sibling driver without build-host rpath, (2) missing toolchain / missing component / missing target error messages containing the exact `rustup` command, (3) `rust2-ts` running when default `cargo` on `PATH` is stable, (4) cold build and warm reuse of the user-cached MIR sysroot plus atomic concurrent creation, and (5) `flake.nix` `packages.ts` and `just ts test` / `just ffi test` passing end-to-end.

## Required

- [Unify the nightly driver workspace and retire rust-toolchain symlinks](/quest/m2/ts-release/workspace-and-toolchains.md) - establishes the unified workspace and tracked `rust-toolchain.toml` files the launcher reads at build time
