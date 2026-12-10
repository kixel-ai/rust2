# [S] Run the translators' own cargo through mbx 2.0's session

## Goal

`rust2-lean` and `rust2-ffi`, run as `just` recipes and tests run them (`cargo run` through mbx's Cargo shim), serve their dependency compiles from mbx's cache again on an empty Cargo target, as [#1232](https://github.com/kixel-ai/rust2/pull/1232) measured with mbx 1.31.

## Plan

Found 2026-12-09 in [#1298](https://github.com/kixel-ai/rust2/pull/1298) on Windows with mbx 2.0.0: a program `cargo run` starts through mbx's shim sees no `RUSTC_WRAPPER` (only `CARGO`, the toolchain's own cargo), and `rust2_driver::cargo::Check` runs `CARGO` with `Wrap::Workspace` forwarding to the environment's `RUSTC_WRAPPER` alone, so its cargo runs outside any mbx session. Running the same `cargo check` through the shim gave 107 of 112 hits on a second empty target.

1. Run `Check`'s cargo through mbx's Cargo shim when the host set one up (`mbx setup --status` names it), keeping the toolchain `CARGO` picks, and leave `RUSTC_WRAPPER` to the shim; mbx caches the dependencies around the `RUSTC_WORKSPACE_WRAPPER` it then sees.
2. Verify with two empty targets on Linux: hits, the `workspace-wrapper` bypasses for the translated crates, and byte-identical output.

## Related

- [rust2-ts dependencies through mbx](/quest/m2/ts-mbx-deps.md) - parked; needs the same session, plus a route for the browser root's package
