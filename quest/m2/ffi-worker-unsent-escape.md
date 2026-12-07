# [M] Home calls that can escape a newly created !Send value through callbacks or &mut parameters

## Goal

Extend `Abi::homed` and its glue and binding callers across Node, Dart, Go, and React Native so any call that can hand out or let escape a newly created `!Send` value through a callback parameter (owned or borrowed) or a `&mut` parameter runs on a persistent home thread, keeping escaped `!Send` values usable and droppable after the call returns. Non-goal: substituting logical thread IDs for physical thread ownership or homing calls whose signature involves no `!Send` types.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1500](https://github.com/kixel-ai/rust2/issues/1500)):

- ✅ Home every call whose signature passes a `!Send` handle (owned or borrowed) into a foreign callback argument or accepts a `&mut` place holding a `!Send` handle (rejected: homing only owned `!Send` callback arguments and `&mut` places, because `Local::share(&self) -> Local` inside `withLocal((local) => { saved = Local.share(local); })` must run on `local`'s owning thread and would still strand `saved` unless `withLocal` itself runs on a persistent home).

Implementation notes:

- On `HEAD`, `ffi/src/abi.rs:1735-1758` (`Abi::homed`) only emits a `_homed` twin when `function.future && !function.send`, `unsent(&function.ok)`, or `function.err` holds a `!Send` handle. Calls that pass a `!Send` value (owned or borrowed, directly or nested in a record/enum/ref) to a callback or populate a `&mut` parameter holding a `!Send` handle have no `_homed` twin, so they run on an ephemeral worker (Node, Dart, React Native) or goroutine (Go), stranding any escaped `!Send` handle on a thread that stops serving it (`Status::NotSend` on later calls, and queued drops that an idle worker may never drain).
- Extend `Abi::homed` (`ffi/src/abi.rs`) to detect `!Send` handles in callback/closure argument types (including nested records/enums/refs and callback trait methods) and `&mut` parameter types, emit the corresponding `_homed` twins in `ffi/src/glue.rs`, and route calls to them across Node, Dart, Go, and React Native. Confirm `rt::Thread::release` lets the home go idle once all escaped values drop (never retaining an idle worker forever).
- Refresh any affected `ffi/surface/` snapshots and verify no `rust2-std` ABI break is introduced.
- Tests: add fixture cases and tests in Node, Dart, Go, and React Native covering:
  - `withLocal` saving `Local.share(local)`, then calling `Local.bump(saved)` and dropping `saved` after `withLocal` returns,
  - a callback receiving an owned `Local` and using and dropping it after the outer call returns,
  - a `&mut` parameter populated with a new `Local` (if supported by the exporter's `&mut` surface),
  - a borrowed `local` still refused after its callback scope ends, and clean drop on the recorded home owner.

## Required

- [Run React Native JSI only on the JavaScript thread's stack](/quest/m0/ffi-jsi-js-thread.md) - lands React Native's worker/home runtime and `with_local` fixture

## Related

- [Lend callback nested calls back to the waiting worker in Node and Dart](/quest/m2/ffi-callback-waiter-lend.md) - handles same-thread reentry for non-homed callbacks

## Closes

- [#1500](https://github.com/kixel-ai/rust2/issues/1500)
