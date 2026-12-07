# [S] Preserve caller thread id while a home drains jobs

## Goal

Execute drained `Job::Run` jobs in `ffi/runtime/std/thread.rs` under the submitting thread's `rt::thread()` id and assign the waiting home thread a stand-in id during `wait_serving`, eliminating the concurrent `Borrow::local` data race on `Send + !Sync` handles without breaking the `rust2-std` ABI. Non-goal: changing the `!Send` homing model.

## Plan

- On `HEAD`, `ffi/runtime/std/thread.rs:104-135` (`Run`) stores no caller thread id, so `home.drain()` inside `wait_serving()` runs another thread `T`'s `Job::Run` under home `H`'s own `rt::thread()` id.
- When `H` holds a `Send + !Sync` handle (`owner = H`) and calls into Dart or Node (`dart::Home::call` / `node::Home::wait` sets `ACTING = H` on OS thread `D`), OS thread `H` simultaneously drains `T`'s job under id `H`, allowing both OS threads `D` and `H` to pass `Borrow::local(H)` concurrently (data race / UB). It also causes false `BUSY` errors when `T` borrows `&X` and calls a homed function on `H`.
- Carry `caller: usize` on `Run`, add a scoped thread-local acting id checked by `rt::thread()` in `ffi/runtime/std/lib.rs:1425-1436`, and give the waiting home thread a fresh `rt::Stand` id while serving (`Job::Drop` included, matching `node.rs:1712-1713`).
- Coordinate with [PR #1402](https://github.com/kixel-ai/rust2/pull/1402) (`ffi-jsi-js-thread.md`) if its `rt::wait` lands first.
- Add a multi-threaded unit/loom test exercising a home waiting on a callback while another thread submits a homed job touching the same `Send + !Sync` handle (verifying `BUSY` instead of concurrent reentrant access, and verifying caller `T`'s own borrow passes).

## Closes

- [#1411](https://github.com/kixel-ai/rust2/issues/1411)
