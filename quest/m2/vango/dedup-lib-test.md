# [L] Eliminate duplicate lib and bin test compilation in vango

## Goal

On toolchains shipping a matching `rustc-dev` component (such as `rust2`'s pinned nightly), `vango test` compiles each eligible workspace `bin` and `lib` crate once instead of twice (`bin` + `bin --test`, `lib` + `lib --test`) via a configless `rustc_driver`—cutting `rust2-ffi` rebuild CPU ~47% and `rust2-ir`-style library rebuild CPU ~31% (70% on test-only edits)—while keeping stock stable workspaces without `rustc-dev` (such as `moq` on `1.98.1`) and non-additive `#[cfg(test)]` crates on standard `rustc` without breaking cache sharing or `clippy` enforcement.

Non-goals: carrying a `rustc` fork for `-Z test-rlib` ([fork ledger](/quest/m4/fork.md) explains why `-Z test-rlib` is unsound when `cfg(test)` alters behavior); replacing a consumer's pinned stable toolchain with nightly; requiring source annotations or `Cargo.toml` changes.

## Plan

Grounded in the 2026-12-09 spike across `swole`, `rust2-ffi`/`rust2-ir`, and `moq` (12 corpus packages):

- **Toolchain & cache-sharing boundary**:
  - `rustc_private` drivers require a matching `rustc-dev` component. Activate driver-based dedup only when the workspace's configured toolchain ships `rustc-dev` (e.g. `rust2`'s nightly, or an explicit opt-in where matching `rustc-dev` is present). On that toolchain, both `vango build` and `vango test` compile workspace `lib`s through the same driver (`reachable_set` export, ~0% measured overhead: `12.12s` vs `12.98s` on `rust2-ir`) so library `.rlib` artifacts are 100% cache-shared between `build` and `test`.
  - Workspaces pinned to stock stable without `rustc-dev` (such as `moq` on `1.98.1`) stay on stock `rustc` with zero toolchain split, still receiving full single-binary linking, coalescing, and `rust-lite` wins.
- **Linting (`clippy`) compatibility**: because one `rustc` process cannot run both external `clippy-driver` and `vango`'s custom `rustc_driver`, either register Clippy lint passes inside `vango`'s driver (linked at the pinned `rustc-dev`) OR run a separate metadata-only `clippy-driver` check pass and gate enabling driver dedup on net CPU savings **after** accounting for the lint pass (never silently skipping `warnings = deny`).
- **Dual-entry `bin` (eliminating `bin` + `bin --test`)**: for binary crates with unit tests and **zero** `test` cfg predicates outside additive `#[cfg(test)] mod` blocks or standalone `#[test]` functions (so `CARGO_BIN_EXE_*` executes identical non-test code), inject a 5-line `#![feature(custom_test_frameworks, test)] #![test_runner(crate::__vango_runner)]` wrapper in memory via `FileLoader` (zero source edits, zero `main()` rewriting via `std::process::Termination::report(main())`). Strip `VANGO_RUN_TESTS` immediately on entry before calling `libtest` or `main()` so spawned children never inherit it. Spike measurement on `rust2-ffi` (`opt-level = 3`): `128.34s + 115.64s = 243.98 CPU-s` (`72.3 MB`) → **`130.23 CPU-s` (`41.2 MB`, -46.6% CPU)**, verified passing both CLI `--help` and all 107/107 unit tests.
- **Private-visibility test overlay crate (Strategy 2A, eliminating `lib` + `lib --test`)**:
  - Compile each eligible workspace `lib` once without `--cfg test`, overriding `providers.queries.reachable_set` to include all local defs so private functions emit external linkage.
  - Synthesize a thin overlay crate containing **both** `#[cfg(test)]` modules **and** standalone `#[test]` functions outside `#[cfg(test)] mod` blocks (rewriting `crate::` → `::<crate>::` with `use ::<crate>::<mod>::*;` per module), compiled with `extern_queries.{visibility, module_children, adt_def}` overrides to unlock private structs, fields, methods, functions, generics, and modules.
  - Verify exact test-listing parity against `cargo test --lib -- --list` (the 2026-12-09 spike ran 12/13 `rust2-ir` unit tests—omitting crate-root `plain_paths_drop_the_verbatim_prefix`—cutting `lib` `12.98s` + `lib --test` `8.01s` = `20.99 CPU-s` to `12.12s + 2.40s = 14.52 CPU-s`, **-30.8% total / -70.0% test-only** with `0s` `lib` rebuild); fall back to `lib --test` on any listing mismatch.
  - Replace the spike's unsafe `adt_def` field-visibility mutation with a sound mechanism (safe `AdtDef` construction or upstreaming a 1-line `rustc_metadata::rmeta::decoder::get_field` lookup through `tcx.visibility(field_did)`).
- **Strict eligibility check & fallback**: classify each crate upfront from its AST and fall back cleanly to standard `lib --test` (still linked into the unified binary by [test-consolidation-and-cutoff](/quest/m2/vango/test-consolidation-and-cutoff.md)) whenever:
  - any `test` cfg predicate (`cfg(test)`, `cfg(not(test))`, `cfg_attr(test, ...)`, `cfg(any(test, ...))`, `cfg!(test)`) appears outside an additive `#[cfg(test)] mod` or standalone `#[test]` function (covering `moq-quic`, `moq-tokio`, `moq-relay`, `moq-congestion`, `moq-auth`, `moq-net`, `cargo-swole`);
  - tests contain `#[cfg(test)]` inherent impls or foreign-trait impls on library types (orphan rule); or
  - a macro expands to an ineligible construct (overlay compilation fails → fall back to `lib --test`).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the DAG scheduler that replaces Cargo's rigid `lib` + `lib --test` graph

## Related

- [Single-binary test linking, pre-linked deps, and early cutoff in vango](/quest/m2/vango/test-consolidation-and-cutoff.md) - links overlay and fallback test objects into grouped unified binaries
- [Fold swole test into vango test](/quest/m2/vango/test-runner.md) - dispatches dual-entry bins and overlay targets via the launch table
- [Waiting: a rustc fork](/quest/m4/fork.md) - records why `-Z test-rlib` is rejected for crates whose `cfg(test)` alters behavior
