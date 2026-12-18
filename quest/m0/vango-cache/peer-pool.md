# [M] Check daemon pool isolation while peers are stalled

## Goal

A second role can commit, query and restore data while the first role stalls in each peer wait. The test fails whenever a stalled operation retains a worker slot.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Assert the existing semaphore’s capacity at observed wait states. Elapsed paused time cannot prove resource ownership across real socket I/O.

In `vango-cache/src/daemon/test.rs`, instrument the test fixture so `peers_hold_no_pool_slot_while_the_daemon_waits_on_them` observes incomplete requests, leases between reads and partial uploads inside the daemon. Keep those connections alive through the assertion and confirm none timed out or disconnected. Synchronize with actual state transitions and inspect the existing `slots` permits when other work is quiescent.

Retain the second socket’s store, input query, lookup, byte read and finish. Run the test alone and in the full lane. Hold a permit through one wait as a negative control. Leave production deadlines and the separate queue timeout tests unchanged.

## Closes

- [#1898](https://github.com/kixel-ai/rust2/issues/1898)
