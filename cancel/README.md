# rust2-cancel

Sweep cancellation in existing async tests with the nightly driver. From this
checkout, select a Cargo workspace and pass test build arguments after `--`.

```sh
just driver cancel --manifest-path ../moq/Cargo.toml --filter stalled_setup -- -p moq-tokio --lib
just driver cancel --first-only --max-boundaries 20 -- -p my-package --test integration
```

The driver builds native libtest binaries in an isolated `rust2-cancel` directory
under the target directory. It skips custom harnesses, ignored tests and
`#[should_panic]` tests. It runs each matching test in a fresh process in the
package directory with Cargo’s package and binary variables and the package’s
`cargo::rustc-env` values. Discovery and
replays share the printed kio simulator seed. Set `KIO_SIM_SEED` to reproduce
it. Discovery must finish. Only use tests whose effects are safe to repeat.
Each replay starts a new process, so
external files, databases and services still need per-run isolation.
The driver waits for the test process alone. Tests that spawn workers must
arrange for their cleanup even if cancellation skips the rest of the test.

## Teardown

The driver guards the test function’s final executor call when it returns
`()` or `Result<(), E>`. This covers Tokio runtime, handle and local set
`block_on` and kio simulator `run` and `run_seeded`, including ordinary
`#[tokio::test]` and `#[kio::test]`. Setup calls, loops, helper functions
and background runtimes do not become independent cancellation targets.
Calling another test as setup runs that test to completion. Only the selected
test’s guard records and replays boundaries.
The future must be passed by value. Boxing or pinning a borrow still leaves
the caller responsible for dropping the future. A selected test fails the sweep, naming
the executor call, when it calls one of these executors but has no
guardable final call or has more than one final call.
It records each chain of workspace suspension sites observed during a root
poll. Nested pending returns only count when the root itself returns pending.
A spawned task running between polls contributes no sites.

A line such as `transfer boundary 2 Poll::Pending … -> Yield …` identifies
the third pending poll (counting from zero). The root site comes last. Inner
sites are sorted so sibling polling order does not affect replay. By default
the driver replays every pending poll up to 64 per test and separately
up to 64 per semantic check. Repeated polls at the same site can expose
different teardown bugs. Use `--max-boundaries N` with a positive integer
to raise or lower the cap. For a quicker sweep, `--first-only` selects only
the first occurrence of each chain, including the empty chain, before
applying the cap.
A shorter run or changed chain fails as a divergent replay.

At the chosen boundary the guard drops its owned future and returns success.
The driver wraps the Tokio test body before pinning so destructors run inside
the runtime. Panics and aborts fail the replay. Trailing code
inside the cancelled future never runs. A test with no guarded pending polls
contributes zero replays. Synchronous machines need a check around the poll
operation to observe cancellation.

## Semantic checks on stable Rust

Add `rust2-cancel` as a dev-dependency. Under an existing executor, supply fresh
state, an async operation and a post-drop assertion or follow-up operation.

```rust
rust2_cancel::check(
    || vec![1, 2],
    async |queue| {
        tokio::task::yield_now().await;
        queue.pop();
    },
    async |queue| assert_eq!(queue.pop(), Some(2)),
).await;
```

The helper runs the operation to completion once. For each selected pending
poll it creates fresh state, drops the operation there and awaits the check
on that state. A synchronous `#[kio::machine]` can expose its polls through
`std::future::poll_fn` inside the target closure. Under stock `cargo test`
there are no probes, so every pending poll is checked. The driver adds
source spans and applies the replay options above. Suspensions inside `check` belong to
that check and do not trigger additional teardown replays. This exercises
the schedules observed during discovery. It cannot infer a missing invariant
or ensure progress for an operation that never completes.
