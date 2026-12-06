# [M] Drop live handle-table Rust objects on Node environment teardown

## Goal

Drop all Rust objects still live in a Node environment's `Home` handle table when that environment tears down, so exiting `worker_threads` workers neither leak Rust objects nor leave background Rust threads calling into a dead worker and aborting the entire Node process via `Route::Gone`. Non-goal: preventing `Route::Gone` aborts from detached Rust threads holding an `Arc` or from a `Drop` impl that synchronously invokes any JS callback (void or value-returning, since both use `runtime::call()` and hit `Route::Gone`).

## Plan

Decided 2026-12-06 (maintainer, `/quest-import` on [#1412](https://github.com/kixel-ai/rust2/issues/1412)):

- ✅ Keep in `m3` alongside Node packaging and accept a later `rust2-std` ABI bump if needed, since Node has no external consumers yet (rejected: pulling into `m1` before `rust2-std 0.2.0` cuts to `release`).

Implementation notes:

- On `HEAD`, `ffi/runtime/std/node.rs:1489-1524` (`Home::teardown`) replaces `*self.table.get()` with an empty `Table` without calling `FREES`, because `Slot` (`node.rs:386-392`) does not record each slot's `free` function index at creation.
- Dropping a Rust object that captured JS callbacks, closures, wakers, or futures does not touch the torn-down `napi_env` or abort once `Home::teardown` clears `HERE` and marks the token routes `Gone`: `rust2_free`, `rust2_waker_drop`, and `rust2_wake` route through `token()`, which silently ignores `Route::Gone` (`ffi/runtime/std/node.rs:2123`). Only synchronous `runtime::call()` invocations (including void JS callbacks) hit `Route::Gone` (`node.rs:2243`) and abort.
- Record the `free` index in `Slot` when inserting handles (`node.rs` + Node glue codegen), and drain live slots through `FREES[free]` during teardown after `HERE` is cleared and token routes are marked `Gone` (consider offloading drops off the exiting JS thread so teardown cannot deadlock on locks/channels).
- Opportunistic cleanup while editing `ffi/runtime/std/node.rs`: update the 10 stale doc comments naming `rt.u64`/`rt.i64`/`rt.ts` (lines 710, 720, 763, 772, 781, 975, 1089, 1094, 1281, 1301, from closed [#1342](https://github.com/kixel-ai/rust2/issues/1342)).
- Add a `worker_threads` teardown test verifying both handle `Drop` execution and that a worker holding a Rust object with a background thread exits cleanly without aborting the parent Node process.

## Closes

- [#1412](https://github.com/kixel-ai/rust2/issues/1412)
