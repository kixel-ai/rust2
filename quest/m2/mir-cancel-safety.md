# [L] MIR poll and yield instrumentation pass for exhaustive cancellation testing

## Goal

Build a zero-config `rustc_driver` MIR instrumentation pass (`nightly/driver/cancel/`, crate/binary `rust2-cancel`) that instruments both `Poll::Pending` returns (covering manual `Future` impls, `poll_fn`, and `#[kio::machine]` state machines) and generated `async` coroutine `Yield` state transitions during test builds, keeping library code under test 100% annotation-free while supporting two complementary sweeps for `moq-net`, `moq-tokio`, `moq-relay`, and `moq.pro` (`sqlx`/`axum`):
1. **Zero-edit teardown sweep** over unmodified existing `#[tokio::test]` and `kio` tests, dropping futures at each discovered `Poll::Pending` or `Yield` point to catch `Drop` panics, destructor assertions, and poisoned locks/aborts.
2. **Semantic cancel-safety sweep** using a tiny test-only helper (`rust2_cancel::check`) that pairs a target future with a post-cancel invariant / follow-up operation, catching silent state corruption (such as partially consumed `read_exact` buffers, lost permits/wakeups, or broken protocol invariants) with the exact `.await` or `Poll::Pending` source span.

Non-goals: duplicating `klaw`'s deterministic state-space model checking (this complements `klaw` on real `tokio`/`sqlx`/`axum` async code where production I/O or external runtimes run), shipping instrumented code in production builds, claiming zero-edit teardown sweeps can detect silent semantic corruption without a post-cancel invariant, or requiring library code under test to opt in via traits or attributes.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Build async cancel-safety testing as a native `rustc_driver` MIR instrumentation pass over `#[tokio::test]` / `kio` tests (covering `moq-net`, `moq-tokio`, `moq-relay`, and `moq.pro` `sqlx`/`axum` without waiting on `mir-vm`; rejected: `mir-vm`-only cancellation testing; building both backends upfront).
- ✅ Make `Poll::Pending` a first-class cancellation boundary alongside coroutine `Yield` points (covering `moq`'s non-coroutine `#[kio::machine]` / manual `Future` / `poll_fn` bridges under real runtimes while staying complementary to `klaw`; rejected: coroutine-`Yield`-only pass).

Implementation:
- **MIR `Poll::Pending` + coroutine `Yield` instrumentation (`nightly/driver/cancel/`):**
  - Hook `mir_built` / `optimized_mir` in a `rustc_driver` wrapper invoked via Cargo (`just driver cancel -- -p <pkg>`) on selected workspace crates' test builds.
  - Instrument every coroutine `poll` body (`Coroutine` MIR with `Yield` terminators / state discriminants) at each `Yield` / resume boundary, AND every `Future::poll` implementation and `Poll`-returning state-machine method in selected workspace crates at every return site yielding `Poll::Pending`, injecting a lightweight runtime probe recording `(fn_def_id, boundary_kind, site_index, span)` in a thread-local cancellation controller. Use nested probes for exact span attribution while counting and scheduling cancellation drops only when the harness-owned outermost future returns `Poll::Pending` (preventing double-counting when an `async fn` awaits a manual `Future` and avoiding impossible mid-poll drops inside combinators like `select!` or `timeout`).
  - Because instrumentation operates purely at MIR level on stock `async fn`, manual `Future`, `poll_fn`, and `#[kio::machine]` bodies, library code under test needs zero opt-in or source edits.
- **Two-tier systematic cancellation sweep harness (tiny test-only runtime linked under `rust2-cancel`):**
  - **Phase 1 (discovery):** run the target future / test once to record the ordered sequence of reachable `(fn, boundary_kind, site_index, span)` transitions.
  - **Tier 1 — Zero-edit teardown sweep (unmodified `#[tokio::test]` / `kio` tests):** replay the test dropping its future immediately after boundary `k` (`k = 0..N`) to catch panics inside `Drop`, destructor invariant assertions, aborts, or leaked/poisoned global locks — explicitly scoped to drop/teardown safety since dropping an unmodified test skips its trailing assertions.
  - **Tier 2 — Semantic cancel-safety sweep (`rust2_cancel::check(setup, |state| target_future, |state| post_cancel_check)`):** for each discovered boundary `k`, run `setup`, poll `target_future` up to boundary `k`, drop it, and execute `post_cancel_check` (verifying shared state invariants, lock/permit release, and that a follow-up operation succeeds without lost data, deadlock, or lost wakeups).
  - Report any failure with the exact MIR `Yield` `.await` or `Poll::Pending` return source span where cancellation broke teardown or the semantic invariant, plus a deterministic replay index.
- **Verification and dogfooding:**
  - Fixtures proving: Tier 1 catches a `Drop`-time panic/broken destructor invariant on an unmodified `#[tokio::test]` with zero test edits; Tier 2 catches both a silent coroutine cancel-unsafe pattern (e.g., partial `tokio::io::AsyncReadExt::read_exact` / half-drained channel across `.await`) and a manual `Future::poll` / `Poll::Pending` state-machine corruption (lost permit/wakeup or stuck state) with exact source spans, while cancel-safe implementations pass every boundary.
  - Dogfood on `moq-net` (including `#[kio::machine]` bridges), `moq-tokio`, `moq-relay`, and `moq.pro` async unit/integration tests, documenting any real cancel-safety bugs discovered.
