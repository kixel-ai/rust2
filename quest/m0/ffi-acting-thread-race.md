# [M] Fix Node/Dart ACTING thread-ID race, JSI foreign-thread execution, and Dart teardown deadlock

## Goal

Eliminate three concurrency and lifetime bugs in `rust2-ffi`'s host-runtime bridges (`ffi/runtime/std/node.rs`, `ffi/runtime/std/dart.rs`, and `ffi/runtime/rt.jsi.hpp`) so two OS threads never share an `rt::thread()` ID, React Native JSI never runs `jsi::Runtime*` on foreign Rust OS threads or destroys `jsi::Function` handles after teardown, and Dart isolate exit never deadlocks waiting Rust threads.

Non-goals: supporting multiple Node `worker_threads` environments (tracked in [ffi-agent-hardening](/quest/m1/ffi-agent-hardening.md)) or changing the C ABI layout.

## Plan

Culprit PRs: [kixel-ai/rust2#980](https://github.com/kixel-ai/rust2/pull/980) (`node.rs`), [kixel-ai/rust2#422](https://github.com/kixel-ai/rust2/pull/422) (`dart.rs`), [kixel-ai/rust2#1134](https://github.com/kixel-ai/rust2/pull/1134) (`rust2-std` extraction), and [kixel-ai/rust2#972](https://github.com/kixel-ai/rust2/pull/972) (`rt.jsi.hpp`).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ fix all three concurrency bugs as an `m0` release blocker (rejected: deferring to `m1` or filing as issues only).

- **Node-API & Dart `ACTING` thread-ID spoofing (`ffi/runtime/std/node.rs`, `ffi/runtime/std/dart.rs`):**
  - Today `serve_relays` hands a call to `Worker #0` with `ACTING = host_tid`, while the JS/Dart host thread loops running queued `Task::Token` / `Task::Drain` callbacks still under `rt::thread() == host_tid`. A re-entrant JS/Dart callback back into Rust dispatches to `Worker #1` with the same `ACTING = host_tid`, letting two OS threads run concurrently with identical `rt::thread()` IDs, racing unsafely on `*Object::depth.get()` (`UnsafeCell<usize>` in `ffi/runtime/std/lib.rs`) and handing out concurrent `&T` references to `!Sync` types.
  - Also clear `ACTING.set(0)` when a Dart worker finishes `run.run()` (`ffi/runtime/std/dart.rs` currently leaves `ACTING` set).
  - Ensure only one OS thread at a time ever holds a given `rt::thread()` identity (e.g. serialize/handoff token execution or assign distinct thread identities while blocking overlapping `!Sync` borrows cleanly with `Status::Thread`), and cover nested callback re-entrancy on a `!Sync` object with a regression test in both Node and Dart.
- **Dart isolate teardown deadlock (`ffi/runtime/std/dart.rs`):**
  - Hook Dart isolate exit (matching `node.rs`'s `HOME.exit()`) so queued `Job`s are abandoned instead of blocking Rust threads forever in `Home::call` on `job.ran.wait(done)`, and avoid leaking a `Box::leak`'d `Home` and permanent idle OS worker threads on isolate exit.
- **React Native JSI foreign-thread execution & teardown UAF (`ffi/runtime/rt.jsi.hpp`):**
  - Stop executing `job(*w->rt)` on arbitrary Rust OS threads while the JS thread parks in `unlocked()`; route JSI runtime calls onto the JS thread's own stack (respecting JSC and debug Hermes stack-limit probes), and ensure `~pending` never destroys `jsi::Function` handles if `CallInvoker` drops a posted lambda after `jsi::Runtime` teardown.
- Bump `rust2-std`'s patch version in `ffi/runtime/std/Cargo.toml` (keeping ABI 1).

## Related

- [Harden rust2-ffi runtime traps for agent callers](/quest/m1/ffi-agent-hardening.md) - follows this fix in `node.rs` and `lib.rs`
