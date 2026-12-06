# [S] Identify the active Dart Home without relying on Dart_CurrentIsolate

## Goal

Track the active Dart `Home` in a scoped thread-local pointer and mark stale same-address `EXITS` entries when `dart::home()` registers a new isolate, eliminating Dart VM UB when a new isolate reuses an exited isolate's `Isolate*` address before `addOnExitListener` fires, without breaking the `rust2-std` ABI. Non-goal: changing Dart isolate lifecycle semantics.

## Plan

- On `HEAD`, `ffi/runtime/std/dart.rs:291-296` checks `!self.exited && Dart_CurrentIsolate() == self.isolate` inside `Home::here()`. If isolate B reuses exited isolate A's `Isolate*` address before A's async native-port `exited()` callback runs, `Home::call()` (line 352) and `relay_drop()` (line 677) can invoke A's `Pointer.fromFunction` inside isolate B (Dart VM crash / UB).
- Every non-leaf Dart-to-Rust entry point (`served`, `free`, `close`, `waker_call`, `run`) already passes `home: &runtime::Home`. Set a scoped thread-local `CURRENT_HOME: Cell<*const Home>` in `Home::serve`, `dart::run`, and around `waker.wake()` in `future_done()` (`ffi/runtime/std/dart.rs:805-817`, using `foreign.home`, since Dart invokes `_dartFutureDone` outside `serve`/`run` and an inline wake that calls back into the same isolate would otherwise deadlock by queueing onto itself). Make `Home::here()` check `std::ptr::eq(CURRENT_HOME.get(), self)` (faster and immune to `Isolate*` address reuse).
- In `dart::home()`, mark any existing `EXITS` entry with the same `isolate` address as exited and abandon its queue so callers waiting on dead isolate A fail immediately instead of hanging.
- Add unit tests for the new contract: a thread running inside `serve`/`run`/`future_done` for home B gets `here() == false` for home A (and `true` for B, including during an inline `future_done` wake), and `dart::home()` marks and abandons stale same-address `EXITS` entries.

## Closes

- [#1397](https://github.com/kixel-ai/rust2/issues/1397)
