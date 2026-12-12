# [S] Forward rust2-ts's unselected crates to an outer vango-shim

## Goal

`rust2-ts` builds under `RUSTC_WRAPPER=vango-shim` cache every crate the translator does not select, after `rust2-ts` applies its sysroot and flags, and run `Translate` on the selected crate every time. That includes the browser root's non-member path dependency. This meets [#1250](https://github.com/kixel-ai/rust2/issues/1250)'s criteria: byte-identical output and source maps, plus a miss when a dependency body, flag value, or sysroot changes.

## Plan

Found in [kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605): `rust2-ts` uses `Wrap::All`. `driver/src/cargo.rs` then overwrites `RUSTC_WRAPPER` with the driver, and `ts/src/driver.rs` runs `rust2_driver::rustc::run` with `forward = false`, so `vango-shim` never sees its crates. `rust2-ffi`'s `Wrap::Workspace` should already cache through the shim, though no test runs it: the shim caches non-member crates compiled by the driver as `RUSTC`, keyed on the driver's digest. It runs `--crate-name ___` probes and workspace crates (under a workspace wrapper other than clippy) uncached, so `record`/`record_cfgs` still run.
- In `Wrap::apply`, keep an existing non-empty `RUSTC_WRAPPER` in a driver-owned variable before setting the driver.
- Move `ts/src/lib.rs` and `ts/src/driver.rs` onto `Invocation::detect` and `Invocation::run`. For a crate with no job, run the saved cache with the driver as its compiler and the driver's `--sysroot` already in argv, as `forward = true` does for mbx.
- Verification: `rust2-ts` and `rust2-ffi` tests across two worktrees under the shim, where the dependency crates hit, the output is byte-identical, and a sysroot change misses.

## Related

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - closes [#1250](https://github.com/kixel-ai/rust2/issues/1250) once active workflows run on the shim
