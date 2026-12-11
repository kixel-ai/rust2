# rust-lite: crate-boundary monomorphization and poll-first linting

## Goal

Ship a `rustc_driver` crate-boundary monomorphization and poll-first `--deny-async` linter in `rust2` ([boundary-lint](/quest/m2/rust-lite/boundary-lint.md); the `panic-abort` benchmark variant moved into [the build-speed benchmark](/bench/build/README.md#panic-abort-for-dev-and-tests)) so `rust2-ffi` and `moq` catch unboxed `tokio::spawn`, unboxed boundary `pub async fn` RPITs, and leaked `async fn`s without forking `rustc`.

Non-goals: adding config files to consumers, regressing release hot-path throughput without measurement (`boundary-lint`'s boxing rules target cold/control-plane boundaries and gate adoption on `swole` runtime benchmarks), shipping custom dev-erased `BTreeMap`/`HashMap` replacements (`erased-collections`, dropped 2026-12-10), or maintaining a custom `reflect!` JSON codec (`reflection-json`, dropped 2026-12-10).

## Plan

Decided 2026-12-09 and amended 2026-12-10 (maintainer, `/quest-plan` portfolio audit):
- ✅ Keep [boundary-lint](/quest/m2/rust-lite/boundary-lint.md) only, while deleting `erased-collections` and `reflection-json` to avoid dev/release collection divergence and bespoke reflection codec upkeep (rejected: keeping all three `rust-lite` crates; deleting `boundary-lint` as well). Upstream `moq` adoption (`kio::spawn`, `usage-derive` replacement, `panic=abort`, boxed `pub async fn`, poll-first `moq-net` core, external test suites) remains tracked on `moq-dev/moq` (`#11223`-`#11227`).

Grounded in the 2026-12-09 `-Zdump-mono-stats`, tiered-pipeline, and retired-instruction spikes:
- Unboxed `tokio::spawn` accounts for **10.5%-16.5%** of `moq-tokio`/`moq-relay` LLVM IR (boxing cuts **-79.1%**, **-84.0%** with `panic=abort`), and unboxed crate-boundary `pub async fn` RPITs also trigger `recursion_depth_exceeding_limit`.
- Default-enabled `async` coroutines in `moq-net` vs `--no-default-features` (poll-first core only) cuts `check` CPU **-60.4%**, `dev build` **-48.3%**, `MIR_checking` **-61.4%**, and `.rmeta` MIR bytes **-92.9%** (`3.37 MB -> 240 KB`), and a `--deny-async` prototype caught 3 leaked `async fn`s still compiled without `async` (`moq-dev/moq#11226`).
