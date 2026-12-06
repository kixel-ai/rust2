# [XS] Stage nested JS callbacks in JSI and emit f.passed() unconditionally

## Goal

Stage nested JavaScript callbacks in `ffi/src/jsi.rs` with unconditional `f.passed()` handoff (and fix the broken nested `Future` lowering on line 807), so a React Native call that throws on a later argument frees staged `r::remote` wrappers without leaking or causing a use-after-free. Non-goal: changing top-level JSI calling conventions.

## Plan

- `ffi/src/jsi.rs:805` lowers nested `Type::Callback` (inside a record, enum, list, option, or tuple) via `self.callback(*i, v, false)` (unstaged `new r::remote`), leaking if a later argument throws. Adjacent line 807 emits `r::future_of(rt, {v})` without the required `bool payload` argument (`ffi/runtime/rt.jsi.hpp:1417`).
- **Critical safety trap:** `ffi/src/jsi.rs:1176-1179` currently emits `f.passed();` only `if !call.gives.is_empty()`. Simply flipping `false` to `true` at line 805 causes a use-after-free whenever a function takes only a nested callback (no top-level `gives`), because `~frame()` deletes `staged` entries on return. Emit `f.passed()` unconditionally before the C call (O(1) on an empty `staged` vector) and check every `lower()` call site that transfers ownership (`receiver`, `written`, `traits`, `closure`, `outgoing`).
- Coordinate with [PR #1402](https://github.com/kixel-ai/rust2/pull/1402) (`quest/m0/ffi-jsi-js-thread.md`), which tracks active `remote` count in `world::relays` and makes leaked `remote`s force worker handoff permanently.
- Add a React Native test calling a function taking a nested callback followed by a throwing argument and verify no leak and no UAF. (Note: `ffi/src/web.rs:1523-1528` has a parallel rollback gap for nested callbacks in web/Node if a follow-up is desired.)

## Closes

- [#1434](https://github.com/kixel-ai/rust2/issues/1434)
