# [S] Lend callback nested calls back to the waiting worker in Node and Dart

## Goal

Lend a synchronous JavaScript or Dart callback's nested Rust call back to the waiting worker thread in `ffi/runtime/std/node.rs` and `ffi/runtime/std/dart.rs` (when that waiter is not already a persistent home), matching React Native's `served` behavior from [PR #1402](https://github.com/kixel-ai/rust2/pull/1402) so lent `!Send` values and Rust `thread_local!` state remain on the waiting thread, and add `withLocal` tests to Node and Dart. Non-goal: relaxing `Thread::own()`'s physical-thread check or running JS/Dart callbacks on a Rust worker.

## Plan

- On `HEAD`, `ffi/runtime/std/node.rs:1690-1701` (`serve_relays`) and `ffi/runtime/std/dart.rs:438-448` (`serve_relays`) always dispatch a callback's nested Rust call to a fresh worker thread while the outer worker waits in `Home::call` (`node.rs:1670-1675`, `dart.rs:390-395`). A `!Send` value created on the waiting worker and lent to the callback (such as `api.withLocal((local) => Local.bump(local))`) fails `Thread::own()` on the fresh worker with `Status::NotSend`, and Rust `thread_local!` state set before the callback is invisible to the nested call.
- Mirror [PR #1402](https://github.com/kixel-ai/rust2/pull/1402)'s `served` pattern (`ffi/runtime/rt.jsi.hpp`) in both `node.rs` and `dart.rs`: when a non-home worker waits on a synchronous callback in `Home::call`, let nested `serve_relays` calls run on that waiting worker (preserving caller `ACTING` thread ID and `rt::Carry` status propagation) until the callback returns.
- Keep the existing `rt::Thread::serve_until` path whenever the waiting thread IS a persistent home so unrelated callbacks stay live while nested calls run, without changing the `rust2-std` ABI.
- Coordinate with [ffi-worker-unsent-escape](/quest/m2/ffi-worker-unsent-escape.md): once that quest homes calls whose signature passes `!Send` handles to callbacks (including `withLocal`), `withLocal` runs on a persistent home (`serve_until`) rather than a pooled worker. Lending nested calls back to the waiting worker still uniquely preserves Rust `thread_local!` state on non-homed callbacks and avoids spawning an extra worker per nesting level.
- Tests: add Node (`ffi/tests/node.ts`) and Dart (`ffi/tests/api.dart`) cases covering a non-homed callback that sets a Rust `thread_local!` and reads it inside a nested Rust call (the primary lending test, which keeps exercising worker lending even after `ffi-worker-unsent-escape` homes `withLocal`), `withLocal` same-waiter reentry (if `with_local` is present and not yet homed), an unrelated foreign-owner `NotSend` refusal, and clean waiter teardown when the callback throws.

## Required

- [Run React Native JSI only on the JavaScript thread's stack](/quest/m0/ffi-jsi-js-thread.md) - settles React Native's worker/callback runtime first (reuse `with_local` and `served` if [PR #1402](https://github.com/kixel-ai/rust2/pull/1402) ships them; otherwise add the fixture helper here)

## Related

- [Home calls that can escape a newly created !Send value](/quest/m2/ffi-worker-unsent-escape.md) - keeps escaped `!Send` values usable after the callback returns

## Closes

- [#1499](https://github.com/kixel-ai/rust2/issues/1499)
