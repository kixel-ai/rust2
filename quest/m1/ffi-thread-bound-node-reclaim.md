# [S] Reclaim OS-thread-bound derived nodes after thread exit

## Goal

Reclaim OS-thread-bound derived nodes in `ffi/runtime/std/refs.rs` once their thread exits (keyed to non-recyclable thread-slot exit state rather than recyclable OS thread IDs) without changing `std_ref`'s C layout or propagating thread exit to `Sync` descendants, verified by short-lived-thread and Loom tests. Non-goals: changing `std_ref`'s C ABI layout or freeing the leaked node pool chunks back to the global allocator.

## Plan

Decided 2026-12-08 (maintainer, `/quest-import` on [#1542](https://github.com/kixel-ai/rust2/issues/1542)): ✅ plan in `m2` as a non-ABI runtime leak fix alongside `m2/ffi-dart-future-exit-leak.md` (rejected: closing as bounded under long-lived thread pools).
Amended 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ promoted from `m2` to `m1` because it is a small `[S]` fix for an unbounded `refs.rs` node leak worth landing before ABI 2 ships (superseding the 2026-12-08 `m2` placement; rejected: keeping in `m2`).

Root cause (from [#1527](https://github.com/kixel-ai/rust2/pull/1527)):

- In `ffi/runtime/std/refs.rs:235-261`, `Derived::reclaim` marks a node dead only when `self.thread == GONE` or any parent `!lend.stands()`. Only `home()` (`refs.rs:882-894`, no-lender borrows) stores `GONE` when its thread exits.
- Derived nodes made by `Ref::new_local(.., send: false)` and `Ref::new_mut(.., send: false)` store `os_thread() | ITSELF` in `Derived::thread` (`refs.rs:674, 683`). Because `os_thread()` hands out unique, never-freed slot addresses (`ffi/runtime/std/lib.rs:1575`), once a short-lived worker thread exits while its parent lender remains unchanged, those nodes can never be used again yet `Derived::reclaim` never frees them, so the node pool grows unboundedly with the count of exited worker threads.

Implementation:

- Record thread exit on the non-recyclable per-thread `os_thread()` slot (for example, an atomic alive/exited state in the never-freed slot, never relying on recyclable OS thread IDs), and publish the exited state only after queued teardown work that can use these nodes (such as `ffi/runtime/std/thread.rs`'s TLS job drain) has completed, since `Ref::hold` traverses `Lender::Through` nodes without setting `HELD`.
- Keep transferable/`Sync` descendants valid after their creating thread exits: `Roots::lends` already strips thread-bound `Through` nodes (`new_local(.., send: false)`), so those can be reclaimed directly at thread exit; for a thread-bound `RefMut` (`new_mut(.., send: false)`), a transferable `&T` child (such as `&u32` lent from `RefMut<(Rc<()>, u32)>`) retains the `RefMut`'s node as its parent, so end direct use of the `RefMut` at thread exit while keeping its lender state alive (deferring reclamation or preserving its epoch) until no valid transferable descendant depends on it (or until its backing lender moves on). Keep `Ref` (`std_ref`) C layout unchanged.
- Add tests in `ffi/tests/refs.rs` covering repeated short-lived worker threads borrowing from one unchanged lender (verifying bounded pool growth and generation invalidation), live-thread non-reclamation, and transferable `Sync` descendants lent from both `new_local(.., send: false)` and `new_mut(.., send: false)` surviving the worker thread's exit while the backing lender still stands, plus a Loom test in `ffi/tests/reclaim.rs` covering concurrent thread teardown, TLS drop ordering, and pool scan.

## Closes

- [#1542](https://github.com/kixel-ai/rust2/issues/1542)
