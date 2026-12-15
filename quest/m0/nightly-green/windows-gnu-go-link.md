# [S] Match Windows GNU Go exports to rustc's native libraries

## Goal

The api fixture and moq stand-in build and link their Go consumers on Windows with exactly the libraries rustc reports for `x86_64-pc-windows-gnu`, including order and duplicates.

## Plan

Reproduce both package builds from [Nightly](https://github.com/kixel-ai/rust2/actions/runs/49168141962). Each Go export appended `-lsynchronization` to its static library's `--print=native-static-libs` output:

- [api fixture](https://github.com/kixel-ai/rust2/actions/runs/49168141962/job/151255555223) reported `-lntdll -lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp`.
- [moq stand-in](https://github.com/kixel-ai/rust2/actions/runs/49168141962/job/151256441105) reported `-lkernel32 -ladvapi32 -lcfgmgr32 -lkernel32 -luser32 -lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp`.

Compare the toolchains and native libraries seen by [extraction](/nightly/extract/src/collect.rs) and [the static library build](/ffi/release/package.py). The [MSVC archive fix](https://github.com/kixel-ai/rust2/pull/1719) covers a different target. Keep the exact link check and verify both packages and their consumers.

## Hosts

- windows
