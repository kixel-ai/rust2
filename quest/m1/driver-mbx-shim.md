# [S] Run rust2-lean's own cargo through mbx 2.0's session

## Goal

`just driver lean`, which starts `rust2-lean` through `cargo run`, serves its dependency compiles from mbx's cache again on an empty Cargo target, as [#1232](https://github.com/kixel-ai/rust2/pull/1232) measured with mbx 1.31, while a caller that deliberately runs without mbx (such as the nightly benchmark's uncached rows) still bypasses it.

## Plan

Found 2026-12-09 in [#1298](https://github.com/kixel-ai/rust2/pull/1298) on Windows with mbx 2.0.0: a program `cargo run` starts through mbx's shim sees no `RUSTC_WRAPPER`, only `CARGO` naming the toolchain's own cargo, and `rust2_driver::cargo::command` runs `CARGO` when set, so the Lean recipe's checks run outside any mbx session. Running the same `cargo check` through the shim gave 107 of 112 hits on a second empty target. The rust2-ffi recipes already avoid this: `ffi/justfile`'s `exporter` builds the binary and runs it with `CARGO` unset, so `command` finds the shim on `PATH`.

1. Give the Lean recipe in `driver/justfile` the same runner pattern as `ffi/justfile`'s `exporter` (build, then run the binary with `CARGO` unset), adding no driver-side shim discovery. `driver/justfile` prepends `RUST2_CARGO_SHIM` to `PATH` whenever the variable and `RUST2_TS_TOOLCHAIN` are set, so the opt-out is a caller that unsets `RUST2_CARGO_SHIM` (not one that only edits `PATH`), and then `command` finds plain cargo.
2. Verify with two empty targets on Windows and Linux: hits, the `workspace-wrapper` bypasses for the translated crates, and byte-identical output.

## Related

- [rust2-ts dependencies through mbx](/quest/m2/ts-mbx-deps.md) - parked; needs the same session, plus a route for the browser root's package
