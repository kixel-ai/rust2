# [M] Verify vango-shim on macOS and track MSVC link inputs on Windows

## Goal

`vango-shim` gets cross-worktree hits for linked crates on macOS (nixpkgs `apple-sdk`, ld64) and on Windows (MSVC `link.exe` and COFF `lld-link`), with every library, CRT object, and SDK file the linker read in the input set. Today Windows links build uncached.

## Plan

Found in [kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605). Its tests and measurements ran on Linux only. The ld64 path (`-Wl,-dependency_info,<tmp>`) and the shim's Windows paths (named-pipe discovery, trampolines as hard links, `PATHEXT` lookup) compile but have never run.
- macOS: run the shim's integration tests on `mini` or `kixtop`, then add a test linking an object whose contents change at a fixed path, as the Linux test does.
- Windows: the shim already interposes the linker, which sees its exact argv and output. `/VERBOSE:LIB` prints `Searching <lib>:` lines, which `link.exe` writes to stdout and rustc discards on success. Parse them, add the object and `.lib` arguments rustc passed, and hash the MSVC toolset, Windows SDK, and CRT directories `LIB` names. Verify that list against a `link.exe /VERBOSE` run on the pinned toolchain.
- Record the CPU time of child processes on Windows (`GetProcessTimes`), which today reports zero.
