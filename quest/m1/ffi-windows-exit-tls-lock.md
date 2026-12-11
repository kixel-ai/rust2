# [S] Avoid locking shared state in rust2-std TLS destructors on Windows process exit

## Goal

Skip shared-mutex teardown and cross-thread drops in `rust2-std`'s thread-local destructors (`Here::drop` in `ffi/runtime/std/thread.rs` and `Kept::drop` in `ffi/runtime/std/lend.rs`) during Windows final process detach (`ExitProcess`), while preserving normal thread-exit and library-unload cleanup, verified by a bounded Windows child-process test. Non-goals: skipping teardown on normal thread joins or on non-Windows platforms.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1522](https://github.com/kixel-ai/rust2/issues/1522)): ✅ track as an m2 runtime fix alongside [ffi-dart-future-exit-leak](/quest/m2/ffi-dart-future-exit-leak.md), since it changes no ABI and does not block `moq`'s v1 API (rejected: m1; closing).
Amended 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ promoted from `m2` to `m1` because it is a small `[S]` fix for a real Windows `ExitProcess` deadlock/hang worth landing before ABI 2 ships (superseding the 2026-12-07 `m2` placement; rejected: keeping in `m2`).

Root cause (class predates [#1520](https://github.com/kixel-ai/rust2/pull/1520) in `Here::drop` and was extended to `Kept::drop` in [#1520](https://github.com/kixel-ai/rust2/pull/1520)):

- On Windows, `ExitProcess` forcefully terminates all other threads before running TLS destructors (`DLL_PROCESS_DETACH`) on the exiting thread. Rust `std`'s Windows `Mutex` has no owner-death detection, so if a terminated thread held `FREE`, `self.jobs`, or any lock acquired by a queued `Drop` (such as `IDLE`), `Here::drop` (`Thread::exit`, which locks `self.jobs` and runs queued `Drop`s) or `Kept::drop` (which locks global `FREE`) hangs process exit indefinitely.

Implementation:

- Detect confirmed Windows final process shutdown once in `rust2-std` (via `RtlDllShutdownInProgress()` or `DLL_PROCESS_DETACH` with `lpvReserved != NULL`), keeping normal thread exit and `FreeLibrary` unload separate so live-home ownership and cleanup from [#1483](https://github.com/kixel-ai/rust2/pull/1483) remain intact.
- During confirmed final process shutdown, skip both `Here::drop`'s queue lock / queued drops and `Kept::drop`'s `FREE` pool return (do not rely on a blanket Windows skip or `try_lock` alone).
- Add a bounded Windows child-process test that exits from one thread while another loops through `Object` creation and drop (with the exiting thread holding a cached node), alongside normal-join controls confirming cleanup still runs when threads exit normally.

## Hosts

- windows - reproduce and verify the Windows `ExitProcess` child-process test.

## Closes

- [#1522](https://github.com/kixel-ai/rust2/issues/1522)
