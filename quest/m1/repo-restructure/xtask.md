# [L] Replace sub-justfiles and non-dispatch sh/* scripts with stable Rust xtask

## Goal

Add a top-level stable Rust `xtask/` crate in the root workspace that replaces all five sub-justfiles (`driver/justfile`, `ffi/justfile`, `ts/justfile`, `kla/justfile`, `release/justfile`), `ffi/msvc.ps1`, and non-dispatch `sh/*` scripts (`sh/cut.py`, `sh/frozen.py`, `sh/promotion.py`, `sh/canary.sh`), unifies `moq` checkout/stand-in management over one `.work/moq` git object cache with independent pins (`ffi`, `ts`, `bench/build`), and reduces the root `justfile` to a thin ~30-line alias shim delegating to `xtask`.

Non-goals: replacing `sh/dispatch.sh` or `sh/coverage.py` (owned by [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md)), rewriting the standalone `bench/build`, `bench/generation`, or `ts/bench` harnesses (owned by [bench-consolidate](/quest/m2/bench-consolidate.md)), or unifying `ffi` and `ts` onto a single `moq` commit pin.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` in `rust2`):
- ✅ Replace all 5 sub-justfiles, `ffi/justfile`'s 1,267 lines of embedded Bash, and non-dispatch `sh/*` scripts with one stable Rust `xtask/` crate, keeping a tiny ~30-line root `justfile` of aliases (rejected: keeping slimmed sub-justfiles; keeping Justfiles with an imported `.just` module).
- ✅ Keep independent `moq` pins for `ffi`, `ts`, and `bench/build` declared in one shared config (`moq.toml`) over a single `.work/moq` git object cache and shared Rust stand-in helper, removing the `../ts/.work/moq` cross-reference hack (rejected: unifying `ffi` and `ts` onto one pin).

Implementation:
- **Unified workspace check/lint/test/fix (`xtask check|lint|test|fix`):**
  - Parameterize the `clippy-driver` + `CARGO_BUILD_WARNINGS=deny` + `cargo fmt` + `cargo shear` + `cargo sort` + `cargo nextest` flow once in Rust for both the root stable workspace and `nightly/` (keeping `RUST2_CARGO_SHIM` / `RUST2_TS_TOOLCHAIN` precedence and native cross-platform path handling with zero `cygpath`, `MSYS2_ARG_CONV_EXCL`, `jq --binary`, or macOS Bash 3.2 workarounds).
  - Replace `sh/cut.py`, `sh/frozen.py`, `sh/promotion.py`, `sh/canary.sh`, and their `sh/*.test.py` suites with `xtask cut|frozen|promotion|canary` and Rust integration tests (leaving only `sh/dispatch.sh` + `sh/coverage.py` until `traced-ci-dispatch` retires them, and `sh/check-mise.py` until `nix-and-mise` retires it).
- **Unified `moq` checkout and FFI/TS recipes (`xtask ffi ...`, `xtask ts ...`):**
  - Store `ffi`, `ts`, and `bench/build` `moq` revisions in one `moq.toml` (keeping `nightly/ts/fixtures/model/Cargo.toml` checked against `moq.toml` so there is no drift) and manage checkouts from one shared `.work/moq` object cache.
  - Move `ffi/justfile`'s recipes (`moq`, `moq-c`, `moq-api`, `surface`, `census`, `transcripts`, `sanitize`, `android`, `browsers`, `shapes`, `corpus`, `protocol`, `macros`, and MSVC env discovery replacing `ffi/msvc.ps1`) and `nightly/ts`'s recipes (`moq`, `census`, `run`) into typed Rust subcommands in `xtask`, eliminating inline `tsconfig.json` `printf`s, `sed`-patched scripts, and manual `sha256sum` shell caching.
  - Keep existing `just ffi ...`, `just ts ...`, `just kla ...`, `just release ...`, `just cut`, `just check`, `just test`, `just ci`, `just fix` ergonomics via a thin ~30-line root `justfile` forwarding to `xtask` (and update `sh/dispatch.sh` and `.github/workflows/` callers).
- Verify `just ci` passes on Linux, macOS, and Windows (checking no shellcheck/shfmt regressions and confirming `xtask` builds fast and stays cached across runs).

## Required

- [Flip root workspace to stable, isolate nightly/, and extract step/](/quest/m1/repo-restructure/workspace-flip.md) - places `xtask/` in the root stable workspace across the final top-level layout
