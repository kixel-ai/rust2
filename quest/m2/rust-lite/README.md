# rust-lite: dev-erased primitives and zero-syn reflection

## Goal

Ship reusable `rust-lite` building blocks in `rust2` (dev-erased `BTreeMap`/`HashMap` collections, a zero-`syn` static `FieldDesc` reflection JSON codec, and a `rustc_driver` crate-boundary monomorphization and poll-first `--deny-async` linter; the `panic-abort` benchmark variant moved into [the build-speed benchmark](/bench/build/README.md#panic-abort-for-dev-and-tests)) so `rust2-ffi` and `moq` cut monomorphization, coroutine, LLVM codegen, and `serde_derive` CPU without forking `rustc`.

Non-goals: adding config files to consumers, or regressing release hot-path throughput without measurement. Dev-erased collections switch back to zero-cost `std::collections` in release via `cfg(debug_assertions)` (or a `vango` cfg); `reflection-json` and `boundary-lint`'s boxing rules apply in release as well (targeting cold/control-plane boundaries) and gate adoption on `swole` runtime benchmarks.

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ build shared `rust-lite` primitives and boundary/poll-first linting in `rust2` (`m2`) for `rust2-ffi` and `moq`, while tracking `moq`'s adoption (`kio::spawn`, `usage-derive` replacement, `panic=abort`, boxed `pub async fn`, poll-first `moq-net` core, external test suites) via upstream issues (`moq-dev/moq#11223`, `#11224`, `#11225`, `#11226`, `#11227`) (rejected: putting all primitives inside `kio` only; skipping shared `rust-lite` crates/lints).

Grounded in the 2026-12-09 `-Zdump-mono-stats`, tiered-pipeline, and retired-instruction spikes:

- `moq-net` already boxes its transport (`transport/boxed.rs`), so remaining monomorphization and frontend CPU concentrates in five places:
  1. `panic=unwind` landing pads and tables (**-17.3%** non-incremental workspace rebuild and **-19.8%** non-incremental warm test rebuild under `panic = "abort"`, but incremental edits -1% to -2%, cold `build` -7.1%, and cold `test-build` +9.0%).
  2. N-way `BTreeMap`/`HashMap` instantiation (**29.1%** of `moq-net`'s LLVM IR; **383** `BTreeMap/Set` + **149** `HashMap/Set` sites in `rust2-ffi`; prototype cuts **-67.8%** at `opt=0` and **-83.3%** at `opt=1`).
  3. Unboxed `tokio::spawn` (**10.5%–16.5%** of `moq-tokio`/`moq-relay`; prototype cuts **-79.1%**, **-84.0%** w/ abort) and unboxed crate-boundary `pub async fn` RPITs (which also trigger `recursion_depth_exceeding_limit`).
  4. Generic `serde_derive` (**46.1%** of `moq-auth`'s LLVM IR; zero-`syn` static `FieldDesc` prototype cuts **-77.4%** warm unwind / **-79.3%** warm abort).
  5. Default-enabled `async` coroutines in core libraries: comparing `moq-net` default (`async`, including Lite/IETF sessions) against `moq-net --no-default-features` (poll-first core only) cuts `check` CPU **-60.4%**, `dev build` **-48.3%**, `MIR_checking` **-61.4%**, and `.rmeta` MIR bytes **-92.9%** (`3.37 MB -> 240 KB`), and a `--deny-async` prototype caught 3 leaked `async fn`s still compiled without `async` (`moq-dev/moq#11226`).
