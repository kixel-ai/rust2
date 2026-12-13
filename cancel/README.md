# rust2-cancel

Sweep cancellation in existing async tests with the nightly driver. From this
checkout, select a Cargo workspace and pass test build arguments after `--`.

```sh
just driver cancel --manifest-path ../moq/Cargo.toml --filter stalled_setup -- -p moq-tokio --lib
just driver cancel --exhaustive --max-boundaries 20 -- -p my-package --test integration
```

The driver builds native libtest binaries in an isolated `rust2-cancel` directory
under the target directory. It runs each matching, non-ignored test in its
package directory in a fresh process. Discovery must finish. Only use tests
whose effects are safe to repeat. Each replay starts a new process, so
external files, databases and services still need per-run isolation.

## Teardown

The driver guards Tokio runtime, handle and local set `block_on` calls and
kio simulator `run` and `run_seeded` calls in test crates that complete with
`()` or `Result<(), E>`, including ordinary `#[tokio::test]` and `#[kio::test]`.
It records each chain of workspace suspension sites observed during a root
poll. Nested pending returns only count when the root itself returns pending.
A spawned task running between polls contributes no sites.

A line such as `transfer boundary 0:2 Poll::Pending … -> Yield …` identifies
the third pending poll of the first guarded entry, with the inner return and
outer await spans. By default only the first occurrence of a chain is replayed.
`--exhaustive` replays every occurrence. `--max-boundaries N` limits the
replays per test and per semantic check. Both indices start at zero.
A shorter run or changed chain fails as a divergent replay.

At the chosen boundary the guard drops its owned future and returns success.
When Tokio lends the executor a pinned reference, returning normally lets the
stack owner drop the body. Panics and aborts fail the replay. Trailing code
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
source spans and site deduplication. This exercises the schedules observed
during discovery. It cannot infer a missing invariant or ensure progress for
an operation that never completes.
