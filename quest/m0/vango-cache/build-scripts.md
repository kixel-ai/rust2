# [M] Cache build-script runs and HOST_CC/HOST_CXX compiles in vango-shim

## Goal

`vango-shim` caches each `build.rs` run and the C/C++ compiles it starts, so a clean or fresh-worktree build skips `-sys` crates' native builds. On this repository's `vango` workspace, a fully cached rebuild still spends 3.9 to 6.3 s of CPU, mostly compiling bundled SQLite in `libsqlite3-sys`'s build script.

Non-goals: replacing Cargo's build-script scheduling, or caching builds of the C toolchain itself.

## Plan

Found in [kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605). Stock Cargo has no `BUILD_SCRIPT_WRAPPER`, so:
- When the shim compiles a `build_script_*` crate (an `--out-dir` of `build/<pkg>-<hash>`), it moves the linked binary to a sibling `.real` and writes a trampoline (this executable) in its place. Cargo runs the trampoline, which keys the run on the real binary's digest and the environment Cargo gives build scripts (`CARGO_*`, `OUT_DIR`, `TARGET`, `HOST`, `PROFILE`, `DEP_*`, `RUSTC*`, and the variables its `rerun-if-env-changed` lines name). A hit restores the `OUT_DIR` tree and replays stdout with host paths. A miss runs the real binary and records its directives and `rerun-if-changed` files as inputs.
- Decided 2026-12-12 (maintainer, on [kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669)): ✅ trace build-script runs here rather than in [shim-and-tracing](/quest/m0/vango-cache/shim-and-tracing.md). On Linux, the trampoline runs a script that prints no `rerun-if-changed` line under `vango_cache::Trace` (as `vango-shim`'s rustc misses do) and keys the run on the inputs it read, leaving out what it wrote to `OUT_DIR`; elsewhere such a run stays uncached. Verification adds a `build.rs` reading an undeclared file across two worktrees: a hit while the file matches and a miss after it changes.
- Set `HOST_CC`/`HOST_CXX` (and `CC_<target>` only where unset) to the shim in `cc` mode, keeping any wrapper already chosen. Key each compile on its arguments verbatim, with path tokens. Track headers through `-MD -MF <tmp>` (GCC and Clang) or `/showIncludes` (MSVC, stripped from the output it forwards).
- Keep host paths in `OUT_DIR`, `cargo:rustc-env=`, and `cargo:rustc-link-search=` directives replayed to Cargo.
- Verification: a `cc`-crate `-sys` fixture across two worktrees (hit, identical `OUT_DIR` bytes), a header edit (miss), a changed `rerun-if-env-changed` variable (miss), and `bench/build/vango-shim.sh` before and after.
