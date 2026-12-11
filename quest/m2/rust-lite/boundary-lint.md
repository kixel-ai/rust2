# [M] rust-lite crate-boundary monomorphization linter on rust2-driver

## Goal

Ship a `rustc_driver` linter on `driver/` (run as a standalone nightly check pass) that checks a workspace crate against `rust-lite` compile-CPU rules and emits spanned diagnostics for every un-allowed violation: unboxed `tokio::spawn` / `JoinSet::spawn` calls, unboxed crate-boundary `pub async fn` RPITs, `pub` generic functions/structs crossing crate boundaries without erasure, and an opt-in `--deny-async` poll-first mode denying `async fn`, `async {}`, `async ||`, and reporting manual `-> impl Future` returns in non-test production code of core crates.

Non-goals: linting `#[derive(Serialize, Deserialize)]` or `std::collections::{BTreeMap,BTreeSet,HashMap,HashSet}` instantiations (their companion `reflection-json` and `erased-collections` crates were dropped on 2026-12-10), or regressing release hot-path throughput without `swole` runtime benchmarks.

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ fold `--deny-async` poll-first enforcement into this `driver/` boundary linter rather than shipping a separate linter crate (rejected: separate binary; skipping poll-first async enforcement).

- Build on `driver/`'s existing nightly `rustc_driver` wrapper so it inspects resolved HIR/MIR/types rather than regexes, runs as its own check-only pass (never fused into stable `moq` codegen builds), reports exact source spans, and skips `--test` targets / `#[cfg(test)]` items in `--deny-async` mode so async unit tests (e.g. `#[moq_clock::test]`) are not flagged.
- **Stable-Cargo suppression compatibility**: register all rules at `deny` level (never `forbid`, so justified exceptions can be allowed); under stock `rustc`, an unregistered custom tool lint like `#[allow(rust_lite::unboxed_spawn)]` is a hard error (`E0710`). Register the tool inside the driver under a dedicated driver cfg (e.g. `--cfg rust_lite_lint`) and document `#[cfg_attr(rust_lite_lint, allow(rust_lite::..., reason = "..."))]` (the dylint pattern, with `unexpected_cfgs` check-cfg declared) so normal stable `cargo build` stays warning- and error-free.
- Rules directly target the 2026-12-09 spikes' top measured CPU multipliers:
  - `--deny-async` for poll-first core crates (`moq-quic`, `moq-net --no-default-features`): prototype's own HIR/type pass added **18ms (0.4%)** inside an existing nightly check (a standalone nightly pass over stable `moq` also pays a separate nightly check of the target crate and its dependencies unless piggybacked on `rust2`'s existing nightly driver runs over `moq-net`), verified `moq-quic` at **0** violations, and caught **3 leaked `async fn`s** in `moq-net --no-default-features` (including 863-line `origin::serve_front`, filed in `moq-dev/moq#11226`). Comparing `moq-net` default (`async`, including Lite/IETF sessions) against `moq-net --no-default-features` (poll-first core only) measured **-60.4%** `check` CPU, **-48.3%** `dev build` CPU, **-39.1%** `release` CPU, **-61.4%** `MIR_checking`, **-38.7%** `mono_partition`, and **-92.9%** `.rmeta` MIR bytes (`3.37 MB -> 240 KB`).
  - Unboxed `tokio::spawn` (`-79.1%` / `-84.0%` instructions when erased; 106 sites in `moq-relay`, 79 in `moq-tokio`).
  - Unboxed crate-boundary `pub async fn` (causes cross-crate coroutine re-codegen and `recursion_depth_exceeding_limit` warnings).
- Boxing rules target cold/control-plane boundaries and gate adoption on `swole` runtime benchmarks so release hot-path throughput does not regress unmeasured.
- Run against `moq` (`moq-quic`, `moq-net --no-default-features`, `moq-relay`) and `rust2-ffi` as a smoke check and verify zero false positives on already-erased boundaries (like `moq-net/src/transport/boxed.rs`).
