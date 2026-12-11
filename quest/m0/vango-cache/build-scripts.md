# [M] Cache build-script runs and HOST_CC/HOST_CXX compiles in vango-shim

## Goal

`vango-shim` caches each `build.rs` run and the C/C++ compiles it starts, so a clean or fresh-worktree build skips `-sys` crates' native builds. On this repository's `vango` workspace, a fully cached rebuild still spends 3.9 to 6.3 s of CPU, mostly compiling bundled SQLite in `libsqlite3-sys`'s build script.

Non-goals: replacing Cargo's build-script scheduling, or caching builds of the C toolchain itself.

## Plan

Found in [kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605). Stock Cargo has no `BUILD_SCRIPT_WRAPPER`, so:
- When the shim compiles a `build_script_*` crate (an `--out-dir` of `build/<pkg>-<hash>`), it moves the linked binary to a sibling `.real` and writes a trampoline (this executable) in its place. Cargo runs the trampoline, which keys the run on the real binary's digest and the environment Cargo gives build scripts (`CARGO_*`, `OUT_DIR`, `TARGET`, `HOST`, `PROFILE`, `DEP_*`, `RUSTC*`, and the variables its `rerun-if-env-changed` lines name). A hit restores the `OUT_DIR` tree and replays stdout with host paths. A miss runs the real binary and records its directives and `rerun-if-changed` files as inputs. Until [shim-and-tracing](/quest/m0/vango-cache/shim-and-tracing.md)'s tracer lands, a script that emits no `rerun-if-changed` line reads unknown files, so its run is not cached.
- Set `HOST_CC`/`HOST_CXX` (and `CC_<target>` only where unset) to the shim in `cc` mode, keeping any wrapper already chosen. Key each compile on its arguments verbatim, with path tokens. Track headers through `-MD -MF <tmp>` (GCC and Clang) or `/showIncludes` (MSVC, stripped from the output it forwards).
- Keep host paths in `OUT_DIR`, `cargo:rustc-env=`, and `cargo:rustc-link-search=` directives replayed to Cargo.
- Verification: a `cc`-crate `-sys` fixture across two worktrees (hit, identical `OUT_DIR` bytes), a header edit (miss), a changed `rerun-if-env-changed` variable (miss), and `bench/build/vango-shim.sh` before and after.
