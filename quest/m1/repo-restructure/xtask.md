# [L] Replace sub-justfiles and non-dispatch sh/* scripts with stable Rust xtask

## Goal

Add a top-level stable Rust `xtask/` crate in the root workspace that replaces all five sub-justfiles (`nightly/driver/justfile`, `ffi/justfile`, `nightly/ts/justfile`, `kla/justfile`, `release/justfile`), `ffi/msvc.ps1`, and non-dispatch/non-promotion `sh/*` scripts (`sh/cut.py`, `sh/frozen.py`, `sh/canary.sh`), unifies `moq` checkout/stand-in management over one `.work/moq` git object cache with independent `ffi` and `ts` pins in `moq.toml`, and reduces the root `justfile` to a thin ~30-line alias shim delegating to `xtask`.

Non-goals: replacing `sh/dispatch.sh` or `sh/coverage.py` (owned by [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md)), replacing the 73-line stdlib `sh/promotion.py` (which `.github/workflows/queue-build.yml` pipes via `git show origin/main:sh/promotion.py | python3 -I -` on `release` merge groups so cuts of older `main` commits still run `main`'s latest verifier without building an `origin/main` Cargo worktree), moving `bench/build`'s `moq` pin out of `bench/build/corpus.toml` before [bench-consolidate](/quest/m2/bench-consolidate.md), rewriting the standalone `bench/build`, `bench/generation`, `bench/ffi/report.py`, or `nightly/ts/bench` harnesses onto a unified `swole` runner (owned by [bench-consolidate](/quest/m2/bench-consolidate.md)), or unifying `ffi` and `ts` onto a single `moq` commit pin.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` and PR #1602 review in `rust2`):
- ✅ Replace all 5 sub-justfiles, `ffi/justfile`'s 1,267 lines of embedded Bash, and `sh/{cut,frozen}.py` + `sh/canary.sh` with one stable Rust `xtask/` crate, keeping a tiny ~30-line root `justfile` of aliases and keeping `sh/promotion.py` standalone for `origin/main`-piped `release` merge groups (rejected: keeping slimmed sub-justfiles; keeping Justfiles with an imported `.just` module; folding `sh/promotion.py` into compiled `xtask`).
- ✅ Keep independent `moq` pins for `ffi` and `ts` declared in one shared config (`moq.toml`) over a single `.work/moq` git object cache and shared Rust stand-in helper, removing the `../ts/.work/moq` cross-reference hack while keeping `bench/build`'s `moq` pin in `bench/build/corpus.toml` until [bench-consolidate](/quest/m2/bench-consolidate.md) moves its runner (rejected: unifying `ffi` and `ts` onto one pin; splitting `bench/build`'s corpus pin across two files early).

Implementation:
- **Unified workspace check/lint/test/fix (`xtask check|lint|test|fix`):**
  - Parameterize the `clippy-driver` + `CARGO_BUILD_WARNINGS=deny` + `cargo fmt` + `cargo shear` + `cargo sort` + `cargo nextest` flow once in Rust for both the root stable workspace and `nightly/` (running `nightly/` Cargo invocations with `nightly/` as cwd or `RUSTUP_TOOLCHAIN` from `nightly/rust-toolchain.toml`, keeping `RUST2_CARGO_SHIM` / `RUST2_TS_TOOLCHAIN` precedence and native cross-platform path handling with zero `cygpath`, `MSYS2_ARG_CONV_EXCL`, `jq --binary`, or macOS Bash 3.2 workarounds).
  - Replace `sh/cut.py`, `sh/frozen.py`, `sh/canary.sh`, and their `sh/*.test.py` suites with `xtask cut|frozen|canary` and Rust integration tests (keeping `sh/promotion.py` + `sh/promotion.test.py` standalone for `queue-build.yml`, leaving `sh/dispatch.sh` + `sh/coverage.py` until `traced-ci-dispatch` retires them, and leaving `sh/check-mise.py` until `nix-and-mise` retires it).
- **Unified `moq` checkout and FFI/TS recipes (`xtask ffi ...`, `xtask ts ...`):**
  - Store `ffi` and `ts` `moq` revisions in one `moq.toml` (keeping `nightly/ts/fixtures/model/Cargo.toml` checked against `moq.toml` so there is no drift) and manage checkouts from one shared `.work/moq` object cache.
  - Move `ffi/justfile`'s recipes (`moq`, `moq-c`, `moq-api`, `surface`, `census`, `transcripts`, `sanitize`, `android`, `browsers`, `shapes`, `corpus`, `protocol`, `macros`, `bench`, `bench-build`, `bench-run`, `bench-android`, `bench-program`, `count`, `hooks`, `caller-size`, and MSVC env discovery replacing `ffi/msvc.ps1`) and `nightly/ts/justfile`'s recipes (`moq`, `census`, `run`, `bench`) into typed Rust subcommands in `xtask` (keeping `just ffi bench`, `just ffi count`, `just ffi bench-android`, and `just ts bench` working while deferring full `bench/ffi/report.py`, `bench/build`, `bench/generation`, and `nightly/ts/bench` unification to [bench-consolidate](/quest/m2/bench-consolidate.md)), eliminating inline `tsconfig.json` `printf`s, `sed`-patched scripts, and manual `sha256sum` shell caching.
  - Keep existing `just ffi ...`, `just ts ...`, `just kla ...`, `just release ...`, `just cut`, `just check`, `just test`, `just ci`, `just fix` ergonomics via a thin ~30-line root `justfile` forwarding to `xtask` (and update `sh/dispatch.sh` and `.github/workflows/` callers).
- Verify `just ci` passes on Linux, macOS, and Windows (checking no shellcheck/shfmt regressions and confirming `xtask` builds fast and stays cached across runs).

## Required

- [Flip root workspace to stable, isolate nightly/, and extract step/](/quest/m1/repo-restructure/workspace-flip.md) - places `xtask/` in the root stable workspace across the final top-level layout
