# [XS] Cancel a sibling binding's Call when Rust drops it as a future

## Goal

Track active `Call` cancellation closures in a shared `@rust2/std` `WeakMap` across Web, Node, and React Native runtimes, so Rust dropping a future returned by a sibling `rust2-ffi` binding cancels that future instead of leaving it running to steal subsequent messages. Non-goal: cancelling arbitrary non-`rust2` JavaScript promises.

## Plan

- `ffi/runtime/rt.ts:1200,1374` (shared by Web and Node) and `ffi/runtime/rt.rn.ts:118,241-243` keep `calls` in module-local state per binding. Once [moq-packages](/quest/m1/ffi-rs/moq-packages.md) splits `moq` into sibling packages sharing `@rust2/std`, passing binding A's `Call` into binding B's future parameter leaves A's Rust future uncancelled when B drops it.
- Keep a module-private `WeakMap<Promise<unknown>, () => void>` inside `ffi/runtime/std.ts` with small register/cancel helpers so each `Call` registers its original cancel closure (tamper-proof against mutated `.cancel` properties), and wire `rt.ts` and `rt.rn.ts` to use it.
- Coordinate with [PR #1447](https://github.com/kixel-ai/rust2/pull/1447) (`quest/m1/ffi-foreign-future-output.md`) if it edits `rt.ts`/`rt.rn.ts` futures first.
- Add a cross-binding test (two bindings sharing `@rust2/std`) proving that dropping a sibling binding's pending `Call` from Rust cancels it cleanly in Web, Node, and React Native.

## Related

- [Split moq-ffi into per-crate packages](/quest/m1/ffi-rs/moq-packages.md) - sibling JS packages sharing `@rust2/std` hit this directly

## Closes

- [#1343](https://github.com/kixel-ai/rust2/issues/1343)
