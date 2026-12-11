# [S] Run rust2-lean and rust2-pub cargo through mbx 2.0's session

## Goal

`just driver lean` (`driver/justfile:40-41`) and `just driver pub` (`driver/justfile:35-36`, `driver/pub/src/cargo.rs:109,247`), which start `rust2-lean` and `rust2-pub` through `cargo run`, serve their dependency compiles from mbx's cache again on an empty Cargo target, while a caller that deliberately runs without mbx (such as the nightly benchmark's uncached rows) still bypasses it.

## Plan

Found 2026-12-09 in [#1298](https://github.com/kixel-ai/rust2/pull/1298) on Windows with mbx 2.0.0: a program `cargo run` starts through mbx's shim sees no `RUSTC_WRAPPER`, only `CARGO` naming the toolchain's own cargo, and `rust2_driver::cargo::command` runs `CARGO` when set, so the Lean recipe's checks run outside any mbx session. Running the same `cargo check` through the shim gave 107 of 112 hits on a second empty target. The rust2-ffi recipes already avoid this: `ffi/justfile`'s `exporter` builds the binary and runs it with `CARGO` unset, so `command` finds the shim on `PATH`.

1. Give both the `lean` and `pub` recipes in `driver/justfile` the same runner pattern as `ffi/justfile`'s `exporter` (build, then run the binary with `CARGO` unset), adding no driver-side shim discovery. `driver/justfile` prepends `RUST2_CARGO_SHIM` to `PATH` whenever the variable and `RUST2_TS_TOOLCHAIN` are set, so the opt-out is a caller that unsets `RUST2_CARGO_SHIM` (not one that only edits `PATH`), and then `command` finds plain cargo.
2. Verify with two empty targets on Windows and Linux: hits, the `workspace-wrapper` bypasses for the translated crates, and byte-identical output.

The launcher restores Lean dependency hits. Pub also needs to route its compiler calls.
mbx 2.0.0 defers all rustc calls to Pub's `RUSTC_WRAPPER`. Using Cargo's workspace
wrapper would skip audit callbacks for path dependencies outside the target workspace.

## Related

- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - supersedes `mbx` wrapper-chaining limits once `vango-shim` cuts over
