# [XS] Link rustc_driver's rpath into the rustc drivers on Linux

## Goal

`rust2-ffi`, `rust2-ts`, `rust2-lean`, and `rust2-pub` binaries built with `cargo build` on Linux embed `-Wl,-rpath,<sysroot>/lib` through `driver/rpath.rs`, so they run directly outside Nix without setting `LD_LIBRARY_PATH`.

Non-goal: changing the Nix flake packages' own rpaths.

## Plan

Culprit PR: [#1142](https://github.com/kixel-ai/rust2/pull/1142) added `driver/rpath.rs` as the shared build script for all four `rustc_driver` binaries, but restricted it to `CARGO_CFG_TARGET_OS == "macos"`, assuming Linux recipes always set `LD_LIBRARY_PATH`. On Linux outside Nix, `cd ts && cargo build --release && target/release/rust2-ts --help` fails immediately with `librustc_driver-*.so: cannot open shared object file`, even though `flake.nix` already links `-Wl,-rpath` on Linux for the Nix packages.

- Extend `driver/rpath.rs` to emit `cargo::rustc-link-arg-bins=-Wl,-rpath,{sysroot}/lib` on both `macos` and `linux`.
- Remove the `LD_LIBRARY_PATH` workaround in `ffi/justfile` where the embedded rpath replaces it.
- Verify `mbx` cache behavior on Nix Linux hosts (checking whether the `/nix/store` link arg behaves as on macOS or needs attention) and test running a freshly built binary with `LD_LIBRARY_PATH` unset.

## Closes

- [#947](https://github.com/kixel-ai/rust2/issues/947)
