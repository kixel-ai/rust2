# [M] Home calls that can escape a newly created !Send value through callbacks or &mut parameters

## Goal

Extend `Abi::homed` and its glue and binding callers across Node, Dart, Go, and React Native so any call that can hand out or let escape a newly created `!Send` value through a callback parameter (owned or borrowed) or a `&mut` parameter runs on a persistent home thread, keeping escaped `!Send` values usable and droppable after the call returns. Non-goal: substituting logical thread IDs for physical thread ownership or homing calls whose signature involves no `!Send` types.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1500](https://github.com/kixel-ai/rust2/issues/1500)):

- ✅ Widen `Abi::homed`'s `makes` condition to include calls whose signature passes a `!Send` handle (owned or borrowed) into a foreign callback argument or accepts a `&mut` place holding a `!Send` handle, while keeping `!receiver`, `!function.jni()`, and occupied `!Send` parameter routing (admitting writable `&mut` places that can start empty, such as `&mut Option<Local>`, so they route to an existing handle's owner when occupied or to a persistent home when empty) (rejected: homing only owned `!Send` callback arguments and `&mut` places, because `Local::share(&self) -> Local` inside `withLocal((local) => { saved = Local.share(local); })` must run on `local`'s owning thread and would still strand `saved` unless `withLocal` itself runs on a persistent home).

Implementation notes:

- On `HEAD`, `ffi/src/abi.rs:1735-1758` (`Abi::homed`) only sets `makes` when `function.future && !function.send`, `unsent(&function.ok)`, or `function.err` holds a `!Send` handle. Calls that pass a `!Send` value (owned or borrowed, directly or nested in a record/enum/ref) to a callback or populate a `&mut` parameter holding a `!Send` handle have no `_homed` twin, so they run on an ephemeral worker (Node, Dart, React Native) or goroutine (Go), stranding any escaped `!Send` handle on a thread that stops serving it (`Status::NotSend` on later calls, and queued drops that an idle worker may never drain).
- Widen `makes` in `Abi::homed` (`ffi/src/abi.rs:1737-1738`) to also detect `!Send` handles in callback/closure argument types (including nested records/enums/refs and callback trait methods) and `&mut` parameter types. Keep `!receiver`, `!function.jni()`, and required `!Send` parameter exclusions at `ffi/src/abi.rs:1757` so methods on a `!Send` receiver stay on their owning thread, and generalize the `optional` parameter guard (`ffi/src/abi.rs:1748-1757`) to also admit writable `&mut` places that can start empty (such as `&mut Option<Local>`), routing them to an existing handle's owner when occupied or to a persistent home when empty. Emit the corresponding `_homed` twins in `ffi/src/glue.rs`, and route calls to them across Node, Dart, Go, and React Native. Confirm `rt::Thread::release` lets the home go idle once all escaped values drop (never retaining an idle worker forever).
- Refresh any affected `ffi/surface/` snapshots and verify no `rust2-std` ABI break is introduced.
- Tests: add fixture cases and tests in Node, Dart, Go, and React Native covering:
  - Required (supported on `HEAD` once `with_local` lands): `withLocal` saving `Local.share(local)`, then calling `Local.bump(saved)` and dropping `saved` after `withLocal` returns; borrowed `local` still refused after its callback scope ends; and clean drop on the recorded home owner.
  - Conditional on exporter support (`ffi/extract/src/collect.rs:5235` currently rejects owned `Type::Object(_)` closure args, and `collect.rs:3595` restricts callback trait methods to `foreign_arg` until [ffi-callback-borrowed-object](/quest/m2/ffi-callback-borrowed-object.md) lands): add fixture tests for owned `!Send` callback args, callback trait methods, or `&mut` places only where the exporter admits them at implementation time, and unit-test `Abi::homed`'s general `makes` rule directly on synthetic IR if those shapes are still rejected by `collect.rs`.

## Required

- [Run React Native JSI only on the JavaScript thread's stack](/quest/m0/ffi-jsi-js-thread.md) - lands React Native's worker/home runtime (reuse `with_local` if [PR #1402](https://github.com/kixel-ai/rust2/pull/1402) ships it; otherwise add it here)

## Related

- [Lend callback nested calls back to the waiting worker in Node and Dart](/quest/m2/ffi-callback-waiter-lend.md) - handles same-thread reentry for non-homed callbacks

## Closes

- [#1500](https://github.com/kixel-ai/rust2/issues/1500)
