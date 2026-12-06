# [XS] Isolate rust2-pub audit fixture in a test-local CARGO_HOME

## Goal

Run `rust2-pub::audit fixture`'s nested Cargo invocations with a test-local `CARGO_HOME`, so `just ci` never flakes on `.config/nextest.toml`'s 60-second timeout waiting on `~/.cargo/.package-cache` locks held by concurrent Cargo processes on a shared host. Non-goal: changing `rust2-pub` runtime behavior or raising nextest's global timeout.

## Plan

- All seven crates under `driver/pub/tests/fixture/` (`api`, `app`, `derives`, `extra`, `facade`, `macros`, `makers`) use only path dependencies and have zero crates.io dependencies.
- Set `CARGO_HOME` to a test-local directory (e.g., `dir.join("cargo-home")`, matching `ffi/release/package.py:2179`) on the `rust2-pub` and `cargo` commands in `driver/pub/tests/audit.rs`, while preserving `RUSTUP_HOME` / `CARGO` toolchain discovery on both Linux/macOS and Windows. Note that a fresh `CARGO_HOME` also isolates the fixture from user-level `~/.cargo/config.toml` (linker, `rustc-wrapper`), which is harmless here since `rust2-pub` already overrides `RUSTC_WRAPPER` and the fixture compiles in ~2 seconds.
- Carries the shared-host cross-process contention case from closed duplicate [#1371](https://github.com/kixel-ai/rust2/issues/1371).

## Closes

- [#1367](https://github.com/kixel-ai/rust2/issues/1367)
