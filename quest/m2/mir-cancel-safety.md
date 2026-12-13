# [L] MIR poll and yield instrumentation pass for exhaustive cancellation testing

## Goal

Build a zero-config `rustc_driver` MIR instrumentation pass (`nightly/driver/cancel/`, package `rust2-cancel-driver`, binary `rust2-cancel`) that instruments both `Poll::Pending` returns (covering manual `Future` impls, `poll_fn`, and `#[kio::machine]` state machines) and generated `async` coroutine `Yield` state transitions during test builds, keeping library code under test 100% annotation-free while supporting two complementary sweeps for `moq-net`, `moq-tokio`, `moq-relay`, and `moq.pro` (`sqlx`/`axum`):
1. **Zero-edit teardown sweep** over unmodified existing `#[tokio::test]` and `kio` tests, dropping futures at each discovered `Poll::Pending` or `Yield` point to catch `Drop` panics, destructor assertions, and poisoned locks/aborts.
2. **Semantic cancel-safety sweep** using a tiny test-only helper (`rust2_cancel::check`) that pairs a target future with a post-cancel invariant / follow-up operation, catching silent state corruption (such as partially consumed `read_exact` buffers, lost permits/wakeups, or broken protocol invariants) with the exact `.await` or `Poll::Pending` source span.

Non-goals: duplicating `klaw`'s deterministic state-space model checking (this complements `klaw` on real `tokio`/`sqlx`/`axum` async code where production I/O or external runtimes run), shipping instrumented code in production builds, claiming zero-edit teardown sweeps can detect silent semantic corruption without a post-cancel invariant, or requiring library code under test to opt in via traits or attributes.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Build async cancel-safety testing as a native `rustc_driver` MIR instrumentation pass over `#[tokio::test]` / `kio` tests (covering `moq-net`, `moq-tokio`, `moq-relay`, and `moq.pro` `sqlx`/`axum` without waiting on `mir-vm`; rejected: `mir-vm`-only cancellation testing; building both backends upfront).
- ✅ Make `Poll::Pending` a first-class cancellation boundary alongside coroutine `Yield` points (covering `moq`'s non-coroutine `#[kio::machine]` / manual `Future` / `poll_fn` bridges under real runtimes while staying complementary to `klaw`; rejected: coroutine-`Yield`-only pass).

Decided 2026-12-13 (maintainer, `/quest-run`, adopting the pre-start revision):

- Split the stable, dependency-free `rust2-cancel` helper and probe ABI in the root workspace from `nightly/driver/cancel`. Stock `cargo test` must exercise real cancellation and post-cancel assertions.
- Hook only `optimized_mir` for target workspace libraries and tests. Probe coroutine suspended-state stores and pending returns of functions and closures returning `Poll`. Keep host dependencies, proc macros and build scripts out. Isolate Cargo output and track the driver in dep-info. Link one target runtime even with the helper as a dev-dependency.
- For Tier 1, wrap the root at known Tokio and kio executor entry points. Discover in a fresh process, then run one process per selected outer pending poll. Return normally from the guard so even a stack-pinned Tokio body drops outside unwinding. Report panics, aborts and divergent replays separately.
- For Tier 2, `rust2_cancel::check(setup, target, post_cancel)` runs a target to completion, then starts fresh for each replay, drops before the invariant and supports follow-up async operations. Exercise synchronous `#[kio::machine]` tests via this helper.
- Scope thread-local probes to one synchronous poll and retain its nested source chain. Index outer pending polls only. Deduplicate chains by default and support `--exhaustive` and `--max-boundaries`. A replay completing before its index fails with the expected site.
- Share the nightly runner behind `just driver cancel` and `just driver lite`. Cover the stable crate and standalone driver in dispatch and its tests.
- Prove detection of unmodified Tokio teardown failures, silent partial consumption and lost manual permits with source spans, and verify safe counterparts. Exercise moq-net including kio, moq-tokio, moq-relay and moq.pro async tests and record any bugs.
