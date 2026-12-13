# [M] Keep nightly LLVM out of Clang's library search on macOS

## Goal

Run `just ts moq` in the macOS dev shell. [The xtask port](https://github.com/kixel-ai/rust2/pull/1759) reproduced the same failure with the original Just recipe and checkout. While linking build scripts, Clang loads nightly Rust's libLLVM.dylib and dyld aborts on the missing `_LLVMInitializeLanaiAsmParser`.

## Plan

Trace [the driver's loader environment](/nightly/driver/launch/src/lib.rs) through Cargo and rustc. Scope the nightly library path to the processes that need rustc_private so the linker resolves its own LLVM. Exercise a real build script and the driver against a clean target in the Nix shell, checking that both the driver and Clang load their intended libraries. Preserve the rustup launch path.

## Hosts

- macos
