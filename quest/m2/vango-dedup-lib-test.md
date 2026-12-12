# [L] Eliminate duplicate bin test compilation and widen the lib test overlay in vango

## Goal

`vango-driver` ([`nightly/driver/vango`](/nightly/driver/vango/src/lib.rs), [vango's docs](/vango/README.md#unit-tests-over-the-library)) already compiles an unoptimized workspace library's unit tests as an overlay over its rlib, cutting `rust2-ir`'s library-and-tests compile from 1.9 to 1.4 CPU-s. Extend it to compile each eligible `bin` once instead of twice (`bin` + `bin --test`), to optimized libraries where it does not slow their code, and to runs under `clippy-driver`, without breaking cache sharing, binary-hash caches, or `clippy` enforcement.

Non-goals: carrying a `rustc` fork for `-Z test-rlib` ([fork ledger](/quest/m4/fork.md) explains why `-Z test-rlib` is unsound when `cfg(test)` alters behavior); replacing a consumer's pinned stable toolchain with nightly; requiring source annotations or `Cargo.toml` changes.

## Plan

- **Optimized libraries**: the driver's `lib` mode now runs only at `opt-level = 0`, since exporting every private item keeps LLVM from internalizing them. Measure runtime speed and binary size of `vango build` outputs of an `opt-level = 3` crate (such as `rust2-ir` under the nightly profile) with and without the driver, and lift `dedup::eligible`'s `opt-level` condition if neither regresses. Measure with [`bench/build/vango-dedup.sh`](/bench/build/vango-dedup.sh), which already alternates stock and driver compiles.
- **Linting (`clippy`) compatibility**: a `RUSTC_WORKSPACE_WRAPPER` now turns the driver off, so `clippy-driver` lints every member on stock compiles. Settle the decision below, then let lint runs keep the overlay, never silently skipping `warnings = deny`.
- **Dual-entry `bin` (eliminating `bin` + `bin --test`)**:
  - Active only in the `panic=unwind` lane (`panic=abort` keeps a standalone `bin --test` harness so `libtest`'s `__RUST_TEST_INVOKE` self-re-exec never enters CLI `main()`).
  - Eligible only for binary crates with unit tests whose `test` cfg usage is strictly additive, as the overlay's checks in `nightly/driver/vango/src/overlay.rs` already decide for libraries, so `CARGO_BIN_EXE_*` executes identical non-test code.
  - **Skip or gate when tests hash `CARGO_BIN_EXE_*`**: if downstream tests or reuse caches hash the executable's bytes, a unit-test-only edit changes the binary digest and invalidates expensive fixture runs. Skip dual-entry for such bins unless an end-to-end measurement on a test-only edit (compile + downstream fixture/test reruns) proves net CPU savings. Before `rust2-ffi` moved into a library, the spike at `opt-level = 3` measured `243.98 CPU-s` (`72.3 MB`) → `130.23 CPU-s` (`41.2 MB`); measure which workspace bins still have unit tests before building this.
  - Inject a minimal safe `#![feature(custom_test_frameworks, test)] #![test_runner(crate::__vango_runner)]` wrapper in memory via `FileLoader` (zero source edits, zero `main()` rewriting via `::vango_test_shim::run(tests, || std::process::Termination::report(main()))`), keeping the `unsafe { std::env::remove_var("VANGO_RUN_TESTS") }` strip inside the external `vango_test_shim` crate so edition-2024 crates with `#![forbid(unsafe_code)]` compile cleanly. Fall back to standalone `bin --test` within the same action, as the library overlay does, if dual-entry compilation fails.

## Waiting

- Maintainer: how should `vango` keep `clippy` enforcement while the driver compiles a member? Today a workspace wrapper turns the driver off, which keeps every lint but forgoes the overlay's savings on lint runs, as rust2's `just test` recipes are.
  - Keep the driver off under a workspace wrapper (Recommended) - no new code; lint runs compile like stock rustc
  - Separate metadata-only `clippy-driver` check pass - lints every member once more, enabled only where the overlay still saves CPU net of the extra pass
  - Register Clippy's lint passes inside `vango-driver` - one compile lints and builds, but the driver must build `clippy_lints` from source at the pinned nightly

## Hosts

- linux - relies on `bench/build` perf counters and ELF test linking

## Related

- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - links overlay and fallback test objects into grouped unified binaries
- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m2/vango-elf-splicing.md) - shares the reusable `extern_queries` private-visibility overlay engine for 1-function surgical hot-splicing
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - dispatches dual-entry bins and overlay targets via the launch table
- [Waiting: a rustc fork](/quest/m4/fork.md) - records why `-Z test-rlib` is rejected for crates whose `cfg(test)` alters behavior
