# [M] Verify vango-shim on macOS and track MSVC link inputs on Windows

## Goal

`vango-shim` gets cross-worktree hits for linked crates on macOS (nixpkgs `apple-sdk`, ld64) and on Windows (MSVC `link.exe` and COFF `lld-link`), with every library, CRT object, and SDK file the linker read in the input set. Today Windows links build uncached.

## Plan

Found in [kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605). Its tests and measurements ran on Linux only. The ld64 path (`-Xlinker -dependency_info -Xlinker <tmp>`) and the shim's Windows paths (named-pipe discovery, trampolines as hard links, `PATHEXT` lookup) compile but have never run.
- Enable `vango/crates/vango-shim/tests/shim.rs` beyond Linux, where its `#![cfg]` limits it today. Its fixture derives a socket path where Windows needs a pipe name, `linked_object_keys_the_binary` passes GNU ld's `-Wl,--threads=1`, which ld64 refuses, and the copied `cargo` shim needs `cargo.exe` on Windows.
- macOS: run the shim's integration tests on `mini` or `kixtop`, then add a test linking an object whose contents change at a fixed path, as the Linux test does.
- Windows: the shim already interposes the linker, which sees its exact argv and output. `/VERBOSE:LIB` prints `Searching <lib>:` lines, which `link.exe` writes to stdout and rustc discards on success. Parse them, add the object and `.lib` arguments rustc passed, and hash the MSVC toolset, Windows SDK, and CRT directories `LIB` names. Verify that list against a `link.exe /VERBOSE` run on the pinned toolchain.
- Port `build_script_runs_and_their_c_compiles_hit_across_worktrees` to Windows with MSVC, beside the narrow `cl` test in `vango/crates/vango-shim/tests/msvc.rs` from [kixel-ai/rust2#1661](https://github.com/kixel-ai/rust2/pull/1661).
- `link.exe` writes no worktree path into a build script's binary (rustc passes `/PDBALTPATH:%_PDB%`), but without `/Brepro` it stamps a fresh COFF timestamp and PDB GUID on every link, so the binary differs even between two links in one worktree. A build script's run keys on its binary, so on MSVC it misses until the script's link is restored from the cache or deterministic.
- Record the CPU time of child processes on Windows (`GetProcessTimes`), which today reports zero.
- Return to Cargo before uploading on Windows too. `vango-shim/src/background.rs` forks a detached uploader on Unix; on Windows the shim still uploads before it exits.
