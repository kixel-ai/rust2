# [S] Measure optimized non-release library test overlays in vango

## Goal

`vango-driver` ([`nightly/driver/vango`](/nightly/driver/vango/src/lib.rs), [vango's docs](/vango/README.md#unit-tests-over-the-library)) already compiles an unoptimized (`opt-level = 0`) workspace library's unit tests as an overlay over its rlib, cutting `rust2-ir`'s library-and-tests compile from 1.9 to 1.4 CPU-s. Measure whether widening `dedup::eligible` to optimized non-release member libraries (`opt-level > 0`, keeping `release` unchanged) saves compile CPU for `build` and `test` without regressing runtime speed or binary size, and widen `dedup::eligible` only if the measurements justify it.

Non-goals: dual-entry `bin` compilation; changing `release` builds; carrying a `rustc` fork for `-Z test-rlib` ([fork ledger](/quest/m4/fork.md) explains why `-Z test-rlib` is unsound when `cfg(test)` alters behavior); replacing a consumer's pinned stable toolchain with nightly; requiring source annotations or `Cargo.toml` changes.

## Plan

✅ Decided 2026-12-13 (maintainer, /quest-run): drop the dual-entry `bin` design and narrow this quest to `[S]` measuring optimized non-release member-library overlays (`opt-level > 0`, keeping `release` unchanged), widening `dedup::eligible` only if measurements justify it. Rejected: dual-entry `bin` compilation (no eligible measured workspace binaries remain, and dual-entry complicates `libtest`'s self-re-exec, fallback, and `CARGO_BIN_EXE_*` integration-cache invalidation) and altering `release` builds.

- **Optimized non-release member libraries**: `dedup::eligible` (`vango/crates/vango/src/dedup.rs`) now requires `profile.opt_level == "0"`, since exporting every private item keeps LLVM from internalizing them. Measure a workspace member library compiled under a non-release profile with actual `opt-level > 0` (such as `rust2-driver` or `rust2-extract` under `nightly/Cargo.toml`'s `[profile.dev.package.*]` `opt-level = 3`, or `rust2-ir` under a non-release `opt-level > 0` profile, keeping `release` unchanged): compare compile CPU for both `vango build` and `vango test --no-run` (extending or following [`bench/build/vango-dedup.sh`](/bench/build/vango-dedup.sh)'s alternating stock/driver runs), plus runtime speed and binary size of `vango build` outputs with and without the driver. Lift `dedup::eligible`'s non-release `opt-level` gate only if the measurements justify it; otherwise record the results and close without widening.
- **Linting (`clippy`)**: settled — a `RUSTC_WORKSPACE_WRAPPER` turns the driver off, so `clippy-driver` lints every member on stock compiles and lint runs forgo the overlay (rejected: a separate metadata-only `clippy-driver` pass; linking Clippy's lint passes into `vango-driver`).

## Hosts

- linux - relies on `bench/build` perf counters

## Related

- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m3/vango-elf-splicing.md) - shares the reusable `extern_queries` private-visibility overlay engine for 1-function surgical hot-splicing
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - launches overlay test targets via the launch table
- [Waiting: a rustc fork](/quest/m4/fork.md) - records why `-Z test-rlib` is rejected for crates whose `cfg(test)` alters behavior
