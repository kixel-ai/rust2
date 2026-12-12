# [L] MIR yield-instrumentation pass for exhaustive async cancellation testing

## Goal

Build a zero-config `rustc_driver` MIR instrumentation pass (`nightly/driver/cancel/`, crate/binary `rust2-cancel`) that instruments generated `async` coroutine `poll` bodies at every MIR `Yield` state transition during test builds, keeping library code under test 100% annotation-free while supporting two complementary sweeps for `moq-tokio`, `moq-relay`, and `moq.pro` (`sqlx`/`axum`):
1. **Zero-edit teardown sweep** over unmodified existing `#[tokio::test]` and `kio` tests, dropping futures at each discovered `Yield` point to catch `Drop` panics, destructor assertions, and poisoned locks/aborts.
2. **Semantic cancel-safety sweep** using a tiny test-only helper (`rust2_cancel::check`) that pairs a target future with a post-cancel invariant / follow-up operation, catching silent state corruption (such as partially consumed `read_exact` buffers or broken protocol invariants) with the exact `.await` source span.

Non-goals: duplicating `klaw`'s deterministic state-space model checking (this complements `klaw` on real `tokio`/`sqlx`/`axum` async code where production I/O or external runtimes run), shipping instrumented code in production builds, claiming zero-edit teardown sweeps can detect silent semantic corruption without a post-cancel invariant, or requiring library code under test to opt in via traits or attributes.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Build async cancel-safety testing as a native `rustc_driver` MIR yield-instrumentation pass over `#[tokio::test]` / `kio` tests (covering `moq-tokio`, `moq-relay`, and `moq.pro` `sqlx`/`axum` without waiting on `mir-vm`; rejected: `mir-vm`-only cancellation testing; building both backends upfront).

Implementation:
- **MIR coroutine `Yield` instrumentation (`nightly/driver/cancel/`):**
  - Hook `mir_built` / `optimized_mir` in a `rustc_driver` wrapper invoked via Cargo (`just driver cancel -- -p <pkg>`) on selected workspace crates' test builds.
  - For each coroutine `poll` body (`Coroutine` MIR with `Yield` terminators / state discriminants), inject a lightweight runtime probe call at each `Yield` / resume boundary recording `(fn_def_id, yield_point_index, span)` in a thread-local cancellation controller.
  - Because instrumentation operates purely at MIR level on stock `async fn` / `async {}` state machines, library code under test needs zero opt-in or source edits (and `poll_fn` / manual `Future` impls can optionally participate at `Poll::Pending` boundaries).
- **Two-tier systematic cancellation sweep harness (tiny test-only runtime linked under `rust2-cancel`):**
  - **Phase 1 (discovery):** run the target future / test once to record the ordered sequence of reachable `(fn, yield_point, span)` transitions.
  - **Tier 1 — Zero-edit teardown sweep (unmodified `#[tokio::test]` / `kio` tests):** replay the test dropping its future immediately after yield point `k` (`k = 0..N`) to catch panics inside `Drop`, destructor invariant assertions, aborts, or leaked/poisoned global locks — explicitly scoped to drop/teardown safety since dropping an unmodified test skips its trailing assertions.
  - **Tier 2 — Semantic cancel-safety sweep (`rust2_cancel::check(setup, |state| target_future, |state| post_cancel_check)`):** for each discovered yield point `k`, run `setup`, poll `target_future` up to yield point `k`, drop it, and execute `post_cancel_check` (verifying shared state invariants, lock/permit release, and that a follow-up operation succeeds without lost data, deadlock, or lost wakeups).
  - Report any failure with the exact MIR `Yield` `.await` source span where cancellation broke teardown or the semantic invariant, plus a deterministic replay index.
- **Verification and dogfooding:**
  - Fixtures proving: Tier 1 catches a `Drop`-time panic/broken destructor invariant on an unmodified `#[tokio::test]` with zero test edits; Tier 2 catches a silent cancel-unsafe pattern (e.g., partial `tokio::io::AsyncReadExt::read_exact` / half-drained channel consuming bytes across `.await` without panicking) with the exact `.await` source span, while a cancel-safe implementation passes every yield point.
  - Dogfood on `moq-tokio`, `moq-relay`, and `moq.pro` async unit/integration tests, documenting any real cancel-safety bugs discovered.
