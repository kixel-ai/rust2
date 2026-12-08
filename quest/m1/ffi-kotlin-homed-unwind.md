# [M] Throw Kotlin closure check failures during homed future make and poll

## Goal

Propagate a Kotlin closure's failed runtime check during a homed future's `make` or `poll` back to the waiting JNI caller as a catchable Kotlin exception while still aborting on genuine Rust panics, without unwinding across `extern "C"` or moving thread-local JNI state to the home thread. Non-goals: changing non-Kotlin bindings or non-check Rust panic semantics.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1513](https://github.com/kixel-ai/rust2/issues/1513)): ✅ fix in m1 across both `make` and `poll` so Kotlin upholds the contract that a failed check raises the language's own error rather than aborting (rejected: closing).

Root cause (pre-existing for `!Send` futures and widened to `Send` futures handing `!Send` values to callbacks by [#1506](https://github.com/kixel-ai/rust2/pull/1506)):

- Three layers currently abort instead of propagating a closure check failure on a homed future:
  1. Both `glue::homed` (`ffi/src/glue.rs:4338`, fresh-home path) and `glue::away` (`ffi/src/glue.rs:4314`, existing-home hop reached from `_homed`'s present branch) call `{name}` (`extern "C"`) instead of `{unwind}_{name}` (`extern "C-unwind"`) inside `home.run`.
  2. `ffi/runtime/std/thread.rs` (`Job::Run`) catches every unwind on the home thread and unconditionally aborts.
  3. `ffi/runtime/jni.rs` computes `below = !ATTACHED || UPCALLS > 1`, which is `false` on a Rust-spawned home thread (`ATTACHED == true`, `UPCALLS == 1`), causing `rt::unwind` to abort before unwinding.
- Layers 2 and 3 affect homed `poll` (`ffi/runtime/std/future.rs` running `poll` inside `owner.run(...)`) as well as eager `make`.

Implementation:

- Allow `home.run` (for Kotlin JNI callers) to mark that a JNI caller is waiting across the hop and transport a caught Kotlin `Unwound` payload back to the waiting JNI thread (still aborting immediately on genuine Rust panics), with one cleanup path and no double drop.
- Update both `glue::homed` and `glue::away` (`ffi/src/glue.rs`) to invoke `{unwind}_{name}` under `kotlin`, and wire the same check-failure transport for homed future `poll` in `ffi/runtime/std/future.rs`.
- Add Kotlin fixture tests distinguishing eager `make` from initial `poll`, covering fresh and existing homes, valid and invalid callback returns, owner routing from [#1506](https://github.com/kixel-ai/rust2/pull/1506), and subsequent ordinary calls in the same JVM process.

## Closes

- [#1513](https://github.com/kixel-ai/rust2/issues/1513)
