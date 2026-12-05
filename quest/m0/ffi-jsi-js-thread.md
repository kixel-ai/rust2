# [L] Run React Native JSI only on the JavaScript thread's stack

## Goal

`rust2-ffi`'s React Native binding (`ffi/runtime/rt.jsi.hpp`) never runs a `jsi::Runtime` call on a foreign Rust OS thread, so JSC's and debug Hermes's stack-limit probes always see the JavaScript thread's own stack, and no `jsi::Function` handle is destroyed after its runtime's teardown. Each React Native export keeps exactly one OS thread per `rt::thread()` ID, as the Node and Dart bridges do after [kixel-ai/rust2#1372](https://github.com/kixel-ai/rust2/pull/1372).

Non-goals: supporting several React Native runtimes acting on one Rust thread at once beyond what `rt.jsi.hpp` supports today, or changing Node's or Dart's bridges.

## Plan

Decided 2026-12-05 (maintainer, on [kixel-ai/rust2#1372](https://github.com/kixel-ai/rust2/pull/1372)): ✅ land the JSI part of the m0 ACTING thread-race fix as its own m0 quest (rejected: in #1372, dropping it), and ✅ fold the `~pending` teardown question into it, re-examined with a Hermes teardown test (rejected: dropping it as not a bug).

Builds on #1372's `rt::Stand`, so start once it merges. Evidence: the m0 audit behind `ffi-acting-thread-race`, and #1372's analysis below. Culprit: [kixel-ai/rust2#972](https://github.com/kixel-ai/rust2/pull/972) (`rt.jsi.hpp`).

- **Foreign-thread execution:** today `unlocked()` frees the runtime while the JavaScript thread runs a call into Rust, and `try_js` lets whichever Rust thread wants JavaScript take it and run `job(*w->rt)` on its own stack. The JavaScript thread is running the Rust call, not waiting, so the only way to run JSI on its stack is Node's shape: move the Rust call onto a worker while the JavaScript thread serves posted jobs until the call ends.
  - The worker then acts as the JavaScript thread for `rt::thread()`, and the JavaScript thread serves under its own stand-in ID meanwhile (as #1372's `rt::Stand` does for Node and Dart), so a re-entrant use of a `!Sync` handle the worker borrows fails with `Status::Thread`.
  - JSI glue is C++ over the C ABI, so it needs a new exported hook, `<prefix>_thread_act(id) -> id`, backed by an `ACTING` like Node's and Dart's. This changes every React Native export's C surface (a `rust2-std` patch bump if the std ABI is untouched; state the migration if it is not).
- **`~pending` teardown:** #1372 could not reproduce a use-after-free. On every path where `CallInvoker` drops a posted lambda after teardown, `~pending` either moves `resolve` and `reject` into a heap pair it leaks (when `post` sees `alive == false`) or posts their deletion, and a moved-from `jsi::Function`'s destructor is a no-op. Re-examine it under the new design and prove it with a Hermes teardown test that drops pending promises' lambdas after the runtime is gone.
- **Tests:** a re-entrant `!Sync` case like #1372's `Tally::hold_dropping` and a check that every JSI call runs on the JavaScript thread, on the Hermes host (`just ffi react-native-host`), plus the teardown test; then a device run (`just ffi react-native-ios` on a macOS host's simulator, or `just ffi react-native-android` on an adb-reachable device).
