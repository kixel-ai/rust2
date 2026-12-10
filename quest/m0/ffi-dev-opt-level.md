# [S] Re-measure rust2-ffi's dev opt-level and set the cheapest

## Goal

`rust2-ffi`'s `[profile.dev.package.rust2-ffi]` `opt-level` is whichever of 3, 1 and 0 makes the merge queue's `ffi` test phase cheapest, cold and warm, with `rust2-driver`, `rust2-extract` and `rust2-ir` held at 3, and the table in `bench/ffi/README.md` ("The export's cache") records the measurement behind it.

Non-goals: changing the other three packages' levels, the release profile, or how the export is cached.

## Plan

The root `Cargo.toml` builds `rust2-driver`, `rust2-extract`, `rust2-ffi` and `rust2-ir` at `opt-level = 3` in dev. The table that justifies it predates [#1369](https://github.com/kixel-ai/rust2/pull/1369), which moved collection, the hot trait-solver loop, out of `rust2-ffi` into `rust2-extract`. What stays in `rust2-ffi` is the generators, mostly string building, and `rustc -Ztime-passes` on an idle **nixos** puts its compile at 28.5 s and 1.88 GiB peak RSS, 80 percent of it in the backend (`LLVM_passes` 11.15 s, `LLVM_thinlto` 6.79 s), against 7.45 s for `rust2-ts` at `opt-level = 0` ([#1550](https://github.com/kixel-ai/rust2/issues/1550)). Every generator edit pays that; whether the generators' run time still earns it back is unmeasured.

Decided 2026-12-09 (maintainer, `/quest-import` on [#1550](https://github.com/kixel-ai/rust2/issues/1550)):

- ✅ Measure, then set the cheapest level (rejected: lowering to 1 on the compile-time breakdown alone, which measures building the driver and not running it).
- ✅ `opt-level` is the only knob: Cargo has no per-package `lto`, and the ThinLTO in the breakdown is rustc's local ThinLTO over the crate's own codegen units, which an optimized build of several units runs by default (rejected: a separate "disable ThinLTO in dev" lever).

Measure as the existing table does, so its rows compare: the stand-in's export alone, `rust2-ffi`'s build, and the queue's whole `ffi` test phase (`just test` since `origin/main`, through `quest gate`), cold (`ffi/target` removed) and warm (`ffi/src/main.rs` touched, or the file that holds the code if [the drivers' libraries](/quest/m0/driver-lib-cache.md) landed first, so `rust2-ffi` rebuilds and nothing else does). One row per level of `rust2-ffi`, 3, 1 and 0, wall and CPU time, each from the same host and commit, with the host, its load average, the commit and the mbx version beside the table. A gap inside the run-to-run noise picks the lower level, which is the cheaper edit. Check that the export's output is byte-identical across the three levels.

Then set the level in the root `Cargo.toml`, rewrite its comment and the README's paragraph under the table to the new numbers, and replace the table's rows that the move of collection made stale rather than appending beside them. If 0 wins, delete the `[profile.dev.package.rust2-ffi]` table.

## Hosts

- linux

## Closes

- [#1550](https://github.com/kixel-ai/rust2/issues/1550)

## Related

- [Split rust2-ffi](/quest/m1/ffi-split/README.md) - moves the generators out of `rust2-ffi` into stable crates, whose levels then need this measurement again
- [Cache the drivers' compiles](/quest/m0/driver-lib-cache.md) - makes `rust2-ffi`'s compile a cache hit on an unchanged tree, which leaves this the cost of an edit
