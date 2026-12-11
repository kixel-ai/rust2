# [L] Eliminate duplicate lib and bin test compilation in vango

## Goal

On toolchains shipping a matching `rustc-dev` component (such as `rust2`'s pinned nightly), `vango test` compiles each eligible workspace `lib` and `bin` crate once instead of twice (`lib` + `lib --test`, `bin` + `bin --test`) via a configless `rustc_driver`—cutting `rust2-ir`-style library rebuild CPU ~31% (70% on test-only edits) and compile CPU on eligible `bin` crates whose tests do not hash `CARGO_BIN_EXE_*`—while keeping stock stable workspaces without `rustc-dev` (such as `moq` on `1.98.1`) and ineligible crates on standard `rustc` without breaking cache sharing, binary-hash caches, or `clippy` enforcement.

Non-goals: carrying a `rustc` fork for `-Z test-rlib` ([fork ledger](/quest/m4/fork.md) explains why `-Z test-rlib` is unsound when `cfg(test)` alters behavior); replacing a consumer's pinned stable toolchain with nightly; requiring source annotations or `Cargo.toml` changes.

## Plan

Grounded in the 2026-12-09 spike across `swole`, `rust2-ffi`/`rust2-ir`, and `moq` (12 corpus packages):

- **Toolchain & cache-sharing boundary**:
  - `rustc_private` drivers require a matching `rustc-dev` component. Activate driver-based dedup only when the workspace's configured toolchain ships `rustc-dev` (e.g. `rust2`'s nightly, or an explicit opt-in where matching `rustc-dev` is present). On that toolchain, both `vango build` and `vango test` compile eligible workspace `lib`s through the same driver (`reachable_set` export, ~0% measured compile overhead: `12.12s` vs `12.98s` on `rust2-ir`) so library `.rlib` artifacts are cache-shared between `build` and `test`. Because exporting private functions removes internal-linkage inlining, measure runtime speed and binary size of `vango build` outputs (especially `opt-level = 3` crates) and skip the `reachable_set` override on `opt-level > 0` / `vango build` if runtime regresses.
  - Workspaces pinned to stock stable without `rustc-dev` (such as `moq` on `1.98.1`) stay on stock `rustc` with zero toolchain split, still receiving full single-binary linking, coalescing, and `rust-lite` wins.
- **Linting (`clippy`) compatibility**: because one `rustc` process cannot run both external `clippy-driver` and `vango`'s custom `rustc_driver`, either register Clippy lint passes inside `vango`'s driver (linked at the pinned `rustc-dev`) OR run a separate metadata-only `clippy-driver` check pass and gate enabling driver dedup on net CPU savings **after** accounting for the lint pass (never silently skipping `warnings = deny`).
- **Dual-entry `bin` (eliminating `bin` + `bin --test`)**:
  - Active only in the `panic=unwind` lane (`panic=abort` keeps a standalone `bin --test` harness so `libtest`'s `__RUST_TEST_INVOKE` self-re-exec never enters CLI `main()`).
  - Eligible only for binary crates with unit tests whose `test` cfg usage is strictly additive (`#[cfg(test)] mod`, standalone `#[test]` functions, and private `#[cfg(test)]` helper items—zero `cfg(not(test))`, `cfg_attr(test, ...)`, `cfg(any(test, ...))`, `cfg!(test)`, or `#[cfg(test)]` fields) so `CARGO_BIN_EXE_*` executes identical non-test code.
  - **Skip or gate when tests hash `CARGO_BIN_EXE_*`**: if downstream tests or reuse caches hash the executable's bytes (e.g. `rust2-ffi`'s `ffi/tests/fixtures/step.rs` and `ffi/src/reuse.rs`), a unit-test-only edit changes the binary digest and invalidates expensive fixture runs (~80s each). Skip dual-entry for such bins unless an end-to-end measurement on a test-only edit (compile + downstream fixture/test reruns) proves net CPU savings. Historical compile-only spike measurement on `rust2-ffi` from before its code moved into a library, whose unit tests now fall under the overlay below (`opt-level = 3`, which also has additive `#[cfg(test)] fn reserved` at `ffi/src/cpp.rs:3013` and binary-hashed fixture caches): `128.34s + 115.64s = 243.98 CPU-s` (`72.3 MB`) → `130.23 CPU-s` (`41.2 MB`, `-46.6%` compile-only CPU), passing both CLI `--help` and 107/107 unit tests.
  - Inject a minimal safe `#![feature(custom_test_frameworks, test)] #![test_runner(crate::__vango_runner)]` wrapper in memory via `FileLoader` (zero source edits, zero `main()` rewriting via `::vango_test_shim::run(tests, || std::process::Termination::report(main()))`), keeping the `unsafe { std::env::remove_var("VANGO_RUN_TESTS") }` strip inside the external `vango_test_shim` crate so edition-2024 crates with `#![forbid(unsafe_code)]` compile cleanly. Fall back to standalone `bin --test` if dual-entry compilation fails.
- **Private-visibility test overlay crate (Strategy 2A, eliminating `lib` + `lib --test`)**:
  - Compile each eligible workspace `lib` once without `--cfg test`, overriding `providers.queries.reachable_set` to include all local defs so private functions emit external linkage.
  - Synthesize a thin overlay crate containing `#[cfg(test)]` modules, standalone `#[test]` functions, and private `#[cfg(test)]` helper items (rewriting `crate::` → `::<crate>::` with `use ::<crate>::<mod>::*;` per module), compiled with `extern_queries.{visibility, module_children, adt_def}` overrides to unlock private structs, fields, methods, functions, generics, and modules.
  - Validate exact test-listing parity against `cargo test --lib -- --list` in `vango`'s own test suite across corpus crates (covering crate-root `#[test]` items such as `rust2-ir`'s `plain_paths_drop_the_verbatim_prefix`, which the 2026-12-09 spike omitted at 12/13 while cutting `lib` `12.98s` + `lib --test` `8.01s` = `20.99 CPU-s` to `12.12s + 2.40s = 14.52 CPU-s`, **-30.8% total / -70.0% test-only** with `0s` `lib` rebuild). During normal builds, verify collected tests with a lightweight `cfg(test)` expansion-only pass inside `vango`'s driver (no codegen—never compiling `lib --test` just to check parity) and fall back to `lib --test` if expansion discovers uncollected/macro-generated `#[test]` items or an ineligible construct.
  - Replace the spike's unsafe `adt_def` field-visibility mutation with a sound mechanism (safe `AdtDef` construction or upstreaming a 1-line `rustc_metadata::rmeta::decoder::get_field` lookup through `tcx.visibility(field_did)`), and keep the `extern_queries.{visibility, module_children, adt_def}` + `reachable_set` overlay engine in a separate per-toolchain `rustc_driver` crate (sharing `driver/` conventions with `driver/vm` and never linking `rustc_private` into the stock-`rustc` `vango` binary itself) so both this quest and [vango-surgical-overlay](/quest/m2/vango-surgical-overlay.md) invoke the same driver without tying `vango` to nightly `rustc-dev`.
- **Strict eligibility check & fallback**: classify each crate upfront from its AST and fall back cleanly to standard `lib --test` / `bin --test` (still linked into the unified binary by [test-linking](/quest/m1/vango/test-linking.md)) whenever:
  - any `test` cfg predicate (`cfg(not(test))`, `cfg_attr(test, ...)`, `cfg(any(test, ...))`, `cfg!(test)`, or `#[cfg(test)]` struct/enum fields) appears anywhere, or `#[cfg(test)]` appears on non-additive items outside `#[cfg(test)] mod`, standalone `#[test]` functions, and private `#[cfg(test)]` helpers (covering `moq-quic`, `moq-tokio`, `moq-relay`, `moq-congestion`, `moq-auth`, `moq-net`, `cargo-swole`);
  - tests contain `#[cfg(test)]` inherent impls or foreign-trait impls on library types (orphan rule); or
  - a macro expands to an uncollected `#[test]` or ineligible construct, or overlay/dual-entry compilation fails.

## Hosts

- linux - relies on `bench/build` perf counters and ELF test linking

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the DAG scheduler that replaces Cargo's rigid `lib` + `lib --test` graph

## Related

- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - links overlay and fallback test objects into grouped unified binaries
- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m2/vango-elf-splicing.md) - shares the reusable `extern_queries` private-visibility overlay engine for 1-function surgical hot-splicing
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - dispatches dual-entry bins and overlay targets via the launch table
- [Waiting: a rustc fork](/quest/m4/fork.md) - records why `-Z test-rlib` is rejected for crates whose `cfg(test)` alters behavior
