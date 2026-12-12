# [L] MIR yield-instrumentation pass for exhaustive async cancellation testing

## Goal

Build a zero-config `rustc_driver` MIR instrumentation pass (`nightly/driver/cancel/`, crate/binary `rust2-cancel`) that instruments generated `async` coroutine `poll` bodies at every MIR `Yield` state transition during test builds, enabling existing `#[tokio::test]` and `kio` tests in `moq-tokio`, `moq-relay`, and `moq.pro` (`sqlx`/`axum`) to systematically cancel futures at every reachable suspension point and verify cancel-safety invariants with zero source annotations and zero runtime harness rewrites.

Non-goals: duplicating `klaw`'s deterministic state-space model checking (this complements `klaw` by testing real `tokio`/`sqlx`/`axum` async code where production I/O or external runtimes run), shipping instrumented code in production builds, or requiring libraries to opt in via traits or attributes.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Build async cancel-safety testing as a native `rustc_driver` MIR yield-instrumentation pass over existing `#[tokio::test]` / `kio` tests (covering `moq-tokio`, `moq-relay`, and `moq.pro` `sqlx`/`axum` without waiting on `mir-vm`; rejected: `mir-vm`-only cancellation testing; building both backends upfront).

Implementation:
- **MIR coroutine `Yield` instrumentation (`nightly/driver/cancel/`):**
  - Hook `mir_built` / `optimized_mir` in a `rustc_driver` wrapper invoked via Cargo (`just driver cancel -- -p <pkg>`) on selected workspace crates' test builds.
  - For each coroutine `poll` body (`Coroutine` MIR with `Yield` terminators / state discriminants), inject a lightweight runtime probe call at each `Yield` / resume boundary recording `(fn_def_id, yield_point_index, span)` in a thread-local cancellation controller.
  - Because instrumentation operates purely at MIR level on stock `async fn` / `async {}` state machines, zero library opt-in or source edits are needed (and `poll_fn` / manual `Future` impls can optionally participate at `Poll::Pending` boundaries).
- **Systematic cancellation sweep harness:**
  - Provide a tiny zero-dependency runtime library linked only under `rust2-cancel` test runs:
    - Phase 1 (discovery): run each selected async test once, recording the exact sequence of reachable `(fn, yield_point)` transitions.
    - Phase 2 (exhaustive drop sweep): replay the test (or marked cancel-safety invariant check) dropping the target future immediately after yield point `k` (`k = 0..N`), then checking that shared state invariants hold, locks/permits are released, no panics occur in `Drop`, and a follow-up operation succeeds without deadlock or lost wakeups.
    - Report failures with the exact MIR `Yield` `.await` source span where cancellation broke the invariant and a deterministic replay seed/index.
- **Verification and dogfooding:**
  - Fixtures proving: a known cancel-unsafe pattern (e.g., holding state mutation across `.await`, buffered `tokio::io::AsyncReadExt::read_exact` / half-drained channel under `select!`) is caught immediately with the exact `.await` source span, while a cancel-safe implementation passes every yield point.
  - Dogfood on `moq-tokio`, `moq-relay`, and `moq.pro` async unit/integration tests, documenting any real cancel-safety bugs discovered.
