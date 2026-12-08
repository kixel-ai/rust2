# [S] Reclaim OS-thread-bound derived nodes after thread exit

## Goal

Reclaim OS-thread-bound derived nodes in `ffi/runtime/std/refs.rs` once their thread exits (keyed to non-recyclable thread-slot exit state rather than recyclable OS thread IDs) without changing `std_ref`'s C layout or propagating thread exit to `Sync` descendants, verified by short-lived-thread and Loom tests. Non-goals: changing `std_ref`'s C ABI layout or freeing the leaked node pool chunks back to the global allocator.

## Plan

Decided 2026-12-08 (maintainer, `/quest-import` on [#1542](https://github.com/kixel-ai/rust2/issues/1542)): ✅ plan in `m2` as a non-ABI runtime leak fix alongside `m2/ffi-dart-future-exit-leak.md` (rejected: closing as bounded under long-lived thread pools).

Root cause (from [#1527](https://github.com/kixel-ai/rust2/pull/1527)):

- In `ffi/runtime/std/refs.rs:235-261`, `Derived::reclaim` marks a node dead only when `self.thread == GONE` or any parent `!lend.stands()`. Only `home()` (`refs.rs:882-894`, no-lender borrows) stores `GONE` when its thread exits.
- Derived nodes made by `Ref::new_local(.., send: false)` and `Ref::new_mut(.., send: false)` store `os_thread() | ITSELF` in `Derived::thread` (`refs.rs:674, 683`). Because `os_thread()` hands out unique, never-freed slot addresses (`ffi/runtime/std/lib.rs:1572`), once a short-lived worker thread exits while its parent lender remains unchanged, those nodes can never be used again yet `Derived::reclaim` never frees them, so the node pool grows unboundedly with the count of exited worker threads.

Implementation:

- Record thread exit on the non-recyclable per-thread `os_thread()` slot (for example, an atomic alive/exited state in the never-freed slot cleared by a thread-local destructor, never relying on recyclable OS thread IDs), and have `Derived::reclaim` treat any `ITSELF`-tagged node whose thread slot has exited as dead while preserving generation-checked reuse and `HELD`/`FREEING` synchronization.
- Preserve [#1527](https://github.com/kixel-ai/rust2/pull/1527)'s lender checks and ensure thread exit does not invalidate transferable or `Sync` descendants that may outlive the thread (`Roots::lends` already strips thread-bound `Through` nodes; verify `new_mut(.., send: false)` descendants as well). Keep `Ref` (`std_ref`) C layout unchanged.
- Add tests in `ffi/tests/refs.rs` covering repeated short-lived worker threads borrowing from one unchanged lender (verifying bounded pool growth and generation invalidation), live-thread non-reclamation, and `Sync` descendants surviving the worker thread's exit, plus a Loom test in `ffi/tests/reclaim.rs` covering concurrent thread teardown and pool scan.

## Closes

- [#1542](https://github.com/kixel-ai/rust2/issues/1542)
