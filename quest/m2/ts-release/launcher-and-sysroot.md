# [L] Shared driver launcher, setup subcommand, and user-cached MIR sysroot

## Goal

`rust2-driver` provides a reusable thin-launcher + sibling `*-driver` architecture, an explicit `setup` subcommand, and a shared OS user-cached MIR sysroot, and `rust2-ts` ships as `[[bin]] rust2-ts` (no `librustc_driver` link) plus `[[bin]] rust2-ts-driver` so it runs cleanly outside Nix on Linux, macOS, and Windows.

Non-goals: splitting `rust2-ffi`, `rust2-pub`, or `rust2-lean` into launchers in this PR (only keep the `rust2-driver` API reusable for them), or publishing to crates.io yet.

## Plan

Implements the core packaging split for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Thin launcher + sibling driver split (`rust2-ts` + `rust2-ts-driver`):**
  - Keep the launcher free of `#![feature(rustc_private)]` and `librustc_driver` linkage (e.g. a pure-stable helper module or `rust2-driver` launcher feature/sub-crate without `rustc_private`) so `rust2-ts` always starts even when the pinned nightly is absent or moved.
  - Ship both `rust2-ts` (default binary matching the crate name, which `crabx` invokes automatically) and `rust2-ts-driver` as `[[bin]]` targets in `ts/Cargo.toml`, so `crabx` archives them together and the launcher locates the sibling driver via `current_exe().parent()`. Update `ts/justfile` recipes, tests, and `bench/generation/run.py` (`Run.binary()` / `Ts.verifier()`, which today exits unless Cargo reports exactly one executable) to build both binaries (`--bins`) for the same profile and select/invoke the `rust2-ts` launcher artifact by Cargo target name so the sibling `rust2-ts-driver` is never missing or stale.
  - **macOS SIP + wrapper modes:** for `Wrap::All` (`rust2-ts`), set `RUSTC_WRAPPER` to the thin launcher `rust2-ts`, not `rust2-ts-driver`. Whenever Cargo invokes the wrapper, the launcher resolves the pinned nightly sysroot, sets `LD_LIBRARY_PATH` (Linux), `DYLD_LIBRARY_PATH` (macOS), or prepends `<sysroot>/bin` to `PATH` (Windows), and `exec`s (Unix) or spawns (Windows) `rust2-ts-driver` directly with no SIP-protected shell in between. For `Wrap::Workspace` (used by `rust2-ffi` with `mbx` in `RUSTC_WRAPPER`), preserve the caller's outer `RUSTC_WRAPPER` untouched and route only `RUSTC_WORKSPACE_WRAPPER` and the driver `RUSTC` role through the launcher so dependency caching is never bypassed.
  - **Pin nightly `CARGO` and `RUSTC`:** `ts/src/cli.rs` relies on `-Zbuild-std` and `CARGO_UNSTABLE_SEPARATE_NIGHTLIES=true`, and `ts/src/driver.rs` queries the wrapped `rustc` for the commit and `rust-src` panic locations. With stable as the `rustup` default, setting only `CARGO` can still leave Cargo passing stable `rustc`. Have the `rust2-ts` launcher set BOTH `CARGO` and `RUSTC` to the resolved pinned nightly's binaries for `Wrap::All` and the MIR sysroot build (respecting explicit overrides such as Nix's wrapper or `RUST2_CARGO_SHIM`).
  - **Remove out-of-package `build = "../driver/rpath.rs"` from `ts/Cargo.toml`:** `ts/Cargo.toml` currently points at `../driver/rpath.rs`, which is outside the `rust2-ts` package and cannot be packaged for crates.io (`cargo package --locked`). Drop `build = "../driver/rpath.rs"` from `ts/Cargo.toml` (relying on the launcher's library-path setup at runtime and `flake.nix`'s `RUSTFLAGS = "-C link-args=-Wl,-rpath,${tsToolchain}/lib"` for Nix builds), and never embed build-host absolute rpaths into prebuilt binaries.
- **Loud toolchain verification + explicit `setup` subcommand:**
  - Embed the pinned nightly channel (`nightly-2026-11-12` read from `rust-toolchain.toml` at build time), required components (`rustc-dev`, `rust-src`; verify in this PR whether `llvm-tools` is actually needed by `rust2-ts` at runtime and drop it from `rust2-ts`'s user requirements if unused), and required target (`wasm32-unknown-unknown`).
  - On a plain run, if the pinned nightly, any required component, or the target is missing from `rustup` (and no explicit Nix sysroot override is set), fail immediately with the exact single copy-pasteable `rustup toolchain install nightly-<date> --component ... --target ...` command (never downloading silently).
  - Add an explicit opt-in `rust2-ts setup` subcommand that runs that `rustup` install command and warms the user-cached MIR sysroot in one step.
- **Shared OS user-cached MIR sysroot (`RUST2_SYSROOT`):**
  - Move MIR sysroot lookup and building into `rust2-driver` (shared by `rust2-ts` and `rust2-ffi`'s `wasm32-wasip1` check).
  - Honor `RUST2_SYSROOT` and migrate every `RUST2_TS_SYSROOT` caller in the same PR: `flake.nix`, `ts/`, `ffi/`, `.github/workflows/nightly.yml` (retargeting the non-Nix fixture and encoder jobs at `RUST2_SYSROOT=` plus a fresh temporary `XDG_CACHE_HOME` so nightly CI exercises a real cold user-cache build rather than silently falling back to the flake's sysroot), `bench/generation/run.py`, `quest.toml`, `bench/ffi/README.md`, and [quest/m2/ts-mbx-deps.md](/quest/m2/ts-mbx-deps.md) (making explicit where a benchmark wants the user cache vs per-target `-Zbuild-std`, e.g. via `RUST2_SYSROOT=build-std` or `--no-sysroot-cache` if needed for measurement).
  - When unset, auto-build std's `.rmeta` (`core,alloc,std,panic_abort`) once per `(rustc_commit, target, profile_hash)` offline from the nightly's vendored `rust-src` into the OS user cache directory (`XDG_CACHE_HOME` / `~/.cache/rust2/sysroot/`, `~/Library/Caches/rust2/sysroot/`, `%LOCALAPPDATA%\rust2\sysroot\`) using atomic temp-dir + rename with `CACHEDIR.TAG` (matching `ts/src/browser.rs`'s pattern) and cross-process locking so concurrent runs do not race.
  - Measure and record the one-time cold MIR sysroot build wall time and cache size in the PR body (confirming the user-cache design beats hosting prebuilt sysroot tarballs).

Tests: unit and integration tests covering (1) launcher invoking sibling driver without build-host rpath, (2) missing toolchain / missing component / missing target error messages containing the exact `rustup` command, (3) `rust2-ts` running when default `cargo` on `PATH` is stable, (4) cold build and warm reuse of the user-cached MIR sysroot plus atomic concurrent creation, and (5) `flake.nix` `packages.ts` and `just ts test` / `just ffi test` passing end-to-end.

## Required

- [Unify the nightly driver workspace and retire rust-toolchain symlinks](/quest/m2/ts-release/workspace-and-toolchains.md) - establishes the unified workspace and tracked `rust-toolchain.toml` files the launcher reads at build time
