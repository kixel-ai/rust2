# [S] Cache MSVC C compiles in vango-shim's build-script runs

## Goal

`vango-shim` caches the `cl.exe` and `clang-cl` compiles a build script runs on MSVC targets, as it already caches GCC and Clang compiles, so a fresh Windows worktree skips `-sys` crates' native builds. Today an MSVC compile passes through and leaves its build script's run uncached.

## Plan

Found in [kixel-ai/rust2#1661](https://github.com/kixel-ai/rust2/pull/1661), which cached build-script runs and GCC/Clang compiles (`vango/crates/vango-shim/src/script.rs` and `cc.rs`).
- Plan `cl` arguments (`/c`, `/Fo`, `/I`, `/D`, `-` and `/` spellings) beside `cc::Plan`, and track headers with `/showIncludes`, stripping its lines from the stdout the shim forwards and stores. Its prefix is localized, so find it once per compiler with a probe, as Ninja's `msvc_deps_prefix` does, rather than forcing `VSLANG`.
- Key `INCLUDE`, `CL`, and `_CL_` as the driver reads them, and pick `cl.exe` as `cc`'s default only where `cc` would (`find_msvc_tools`), or leave the default uncached.
- Verification: the `-sys` fixture of `build_script_runs_and_their_c_compiles_hit_across_worktrees` on Windows across two worktrees, and a header edit.

## Hosts

- windows

## Required

- [Verify vango-shim on macOS and track MSVC link inputs on Windows](/quest/m0/vango-cache/macos-windows-links.md) - enables the shim's integration tests on Windows
