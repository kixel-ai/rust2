# [S] Discover MSVC and the SDK in local C++ recipes

## Goal

Both `just ffi test cpp` and `just ffi moq-cpp` build and run from a plain Windows Git Bash SSH session.

## Plan

Trace compiler discovery through the fixture runner and `moq-cpp-run`, which invokes `cl` directly. Share the Windows nightly’s Visual Studio discovery and developer environment setup where both entry points can use it. Verify both from a fresh shell and preserve explicit toolchain choices in initialized environments.

## Hosts

- windows - verify the native Windows behavior.

## Closes

- [#1219](https://github.com/kixel-ai/rust2/issues/1219)
