# [M] Deterministic kio and tokio::sync async shims in mir-vm

## Goal

Add a deterministic single-threaded async executor, virtual clock/timer queue, and native shims for `kio` and `tokio::sync` primitives (`mpsc`, `oneshot`, `watch`, `broadcast`, `Notify`, `Mutex`, `RwLock`, `Semaphore`) inside `driver/vm`, expanding `vango test --yolo` and `vango test --mir` beyond pure sync crates to cover `moq-net --features async` and `moq.pro` async unit tests with zero OS threads and zero LLVM codegen.

Non-goals: emulating real OS networking sockets, real-time OS timers, or multi-threaded `tokio` work-stealing inside `driver/vm` (those stay on native `vango test`), or introducing a native `.so` FFI bridge or Cranelift JIT.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ extend `mir-vm` with deterministic single-threaded `kio` + `tokio::sync` shims so `vango test --yolo` / `--mir` covers `moq-net --features async` and `moq.pro` async unit tests (while keeping `mir-vm` free of native `.so` bridges and OS threads; rejected: keeping `mir-vm` strictly sync forever; adding `mir-vm`-based model checking duplicating `klaw`).

Amended 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ gate this quest on post-overlay measurements from [vango-surgical-overlay-bloat](/quest/m2/vango-surgical-overlay-bloat.md) and [affected-tests](/quest/m1/vango/affected-tests.md) before investing in a custom async runtime inside `mir-vm` (rejected: keeping `async-shims` unblocked ahead of overlay bloat and affected-test wins).

Implementation:
- **Single-threaded deterministic async runtime in `driver/vm`:**
  - Implement a minimal `Waker` + ready-task FIFO queue and deterministic virtual clock (`Instant` / `sleep` / `timeout` auto-advancing when all tasks are parked, matching `tokio::time::pause()` and `kio`'s deterministic clock semantics).
  - Intercept `#[tokio::test]` / `tokio::runtime::Builder::new_current_thread` / `kio` runtime entry points in the MIR VM shim table, refusing multi-threaded runtime configs (`new_multi_thread`) or real OS I/O calls cleanly at static validation with source spans.
- **Native shims for `kio` and `tokio::sync`:**
  - Shim `tokio::sync::{mpsc, oneshot, watch, broadcast, Notify, Mutex, RwLock, Semaphore}` and `tokio::task::{spawn, spawn_local, yield_now}` + `JoinHandle` cancellation/drop semantics directly in `driver/vm`'s generational arena (avoiding `tokio`'s internal unsafe intrusive linked lists and futex syscalls).
  - Shim `kio` runtime/clock/task hooks used by `moq-net --features async`.
  - Guarantee exact Rust drop order, wake semantics, and closed-channel errors by differential testing every primitive against native `cargo test`.
- **Verification and benchmark:**
  - Prove differential equivalence against native `cargo test` on `moq-net --features async` unit tests (at `moq.toml`'s `build_rev`) and a `tokio::sync` + virtual-timer fixture under both `--yolo` and `--mir`.
  - Add an `moq-net --features async` row to [the build-speed benchmark](/bench/build/README.md) comparing `vango test --yolo` / `--mir` vs native `vango test` and `cargo test`.

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Waiting

- Maintainer: after [vango-surgical-overlay-bloat](/quest/m2/vango-surgical-overlay-bloat.md) and [affected-tests](/quest/m1/vango/affected-tests.md) land and record the `moq-net --features async` edit-to-verdict benchmark (covering both eligible sync edits and non-spliceable `async fn` rebuilds), decide whether maintaining custom `kio` and `tokio::sync` async shims in `mir-vm` still pays for itself over native surgical splice + `--affected`
  - Drop async shims and keep mir-vm pure/sync (Recommended) - if native surgical splice/rebuilds + `--affected` already deliver fast edit-to-test-verdict on real `moq-net --features async` tests, avoid maintaining a parallel custom async runtime
  - Build async shims in mir-vm - proceed if `mir-vm` still delivers a clear multiplier on async edit-to-verdict CPU (especially for non-spliceable `async fn` edits) over native `vango`

## Required

- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - provides the flat bytecode VM, shim dispatch table, and `bench/build` harness
- [Wire mir-vm into vango as vango test --yolo and --mir](/quest/m2/mir-vm/vango-integration.md) - integrates `driver/vm` into `vango`'s DAG and `.r2ir` cache
- [Profile and cut surgical-overlay splice latency, binary bloat, and async edit baseline](/quest/m2/vango-surgical-overlay-bloat.md) - establishes the native sync-splice and `async fn` rebuild edit-to-verdict baseline on `moq-net --features async`
- [Per-test affected selection in vango test](/quest/m1/vango/affected-tests.md) - establishes the native local-only inner-loop `test-run` floor on `moq`
