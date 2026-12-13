# [S] Exercise the C borrow diagnostics in the macOS dev shell

## Goal

Make `just ffi test --test fixtures -- --exact api_c` check every wrong reference on macOS. [The xtask port](https://github.com/kixel-ai/rust2/pull/1759) reproduced the failure on its unchanged base. Nix's Clang wrapper adds library search paths to the syntax-only invocation, so `-Werror` rejects the unused flags before Clang reports the expected type.

## Plan

Keep linker-only inputs out of the [negative syntax checks](/ffi/tests/fixtures.rs) while preserving the SDK headers, warning policy and real link flags. Verify that each diagnostic still names the expected reference and that a valid call compiles with the same options. Run the fixture on macOS and Linux.

## Hosts

- macos
