# [M] Add --deny-alloc and --deny-lock hot-path checks to rust-pure

## Goal

Extend `rust2-pure` with `--deny-alloc` / `#[cfg_attr(rust_pure, rust_pure::no_alloc)]` and `--deny-lock` / `#[cfg_attr(rust_pure, rust_pure::no_lock)]` so real-time and data-plane hot paths (such as `moq-audio`'s mixer callback and `moq`'s QUIC receive/frame-drop paths) prove at compile time that they never allocate, free/drop heap memory, or take blocking OS locks, reporting full MIR call-chain source spans instead of relying on comments or MIR-text awk scripts.

Non-goals: forbidding lock-free atomics (`core::sync::atomic::*`), static lock-order / deadlock graph analysis (which stays at runtime via `KIO_LOCK_ORDER` and deterministic scheduling), or expanding `m1` `rust-pure` scope ahead of [pure-crates](/quest/m1/rust-pure/pure-crates.md).

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Add `--deny-alloc` / `rust_pure::no_alloc` and `--deny-lock` / `rust_pure::no_lock` as a follow-on `m2` quest over `rust-pure`'s leaf-import MIR reachability walker so it replaces fragile MIR-text scripts without delaying `m1` purity and `--deny-panic` (rejected: folding into `m1` `rust-pure` now; dropping resource-effect checks).

Implementation:
- **Leaf-import resource-effect classification (`nightly/driver/pure/`):**
  - Reuse [pure-crates](/quest/m1/rust-pure/pure-crates.md)'s monomorphized MIR reachability walker (including `Drop` glue, trait/`dyn`, closure, and vtable expansion over the MIR sysroot) so violations stay decided by leaf foreign imports rather than brittle `std` module path denylists.
  - **`--deny-alloc` / `rust_pure::no_alloc`:** refuse any reachable Rust allocator symbol (`__rust_alloc`, `__rust_alloc_zeroed`, `__rust_realloc`, `__rust_dealloc`, `__rust_alloc_error_handler`) or C allocator import (`malloc`, `calloc`, `realloc`, `free`, `posix_memalign`, `aligned_alloc`). Because drop glue is walked, dropping a `Vec`, `Box`, `String`, or final `Arc` inside a `no_alloc` function is caught automatically.
  - **`--deny-lock` / `rust_pure::no_lock`:** refuse any reachable OS blocking-lock, futex, condvar, or thread-parking foreign import—including Linux generic `libc::syscall` calls classified by constant syscall number (`SYS_futex`, etc., since Linux `std::sync::Mutex`/`Condvar`/thread parking route through `libc::syscall`), POSIX `pthread_mutex_*` / `pthread_rwlock_*` / `pthread_cond_*` / `sched_yield`, macOS `os_unfair_lock_*` / `__ulock_wait` / `__ulock_wake`, and Windows `AcquireSRWLock*` / `WaitOnAddress`—while allowing lock-free atomics and pure computation.
  - Support scoped `#[cfg_attr(rust_pure, allow(rust_pure::alloc, reason = "..."))]` and `allow(rust_pure::lock, reason = "...")` escape hatches and emit concise call-chain diagnostics with exact `file:line:col` spans from the checked root to the leaf allocator/lock call.
- **Verification and dogfooding:**
  - Fixtures proving: fixed-capacity slices/ring buffers and atomics pass; hidden `Vec::push`, `format!`, dropping a heap-backed type (e.g., `ring::Consumer` / `Box` / `Vec`), `Mutex::lock`, and `RwLock::read` all fail with complete call-chain spans (including deliberately broken variants of a passing hot path).
  - Pilot on `moq-audio/src/playback/mixer.rs`'s output callback and `moq`'s QUIC receive/frame-drop hot paths, confirming equivalent or stronger coverage before replacing MIR-text scripts.

## Required

- [Build rust-pure driver and pure-crate MIR reachability check](/quest/m1/rust-pure/pure-crates.md) - provides the `rust2-pure` driver, MIR sysroot plumbing, and leaf-import reachability walker

## Related

- [Add --deny-panic and rust_pure::no_panic to rust-pure](/quest/m1/rust-pure/no-panic.md) - sibling `rust2-pure` check over the same walker
