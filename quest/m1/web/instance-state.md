# [S] Publish the web runtime's instance state in one step

## Goal

`ffi/runtime/rt.ts` builds, publishes, and tears down a loaded module's per-instance state in one place each, so no per-instance variable can leak into the next instance and no call can run on a fresh instance before its trap state is cleared.

## Plan

- Found in review of [kixel-ai/rust2#1633](https://github.com/kixel-ai/rust2/pull/1633): `unload()` resets about 25 module-level variables by hand, while `instantiate()` and `load()`'s `finally` set overlapping subsets at different times. Both of that PR's fix commits patched state one of those places forgot or cleared at the wrong moment.
- `instantiate()` builds and returns the instance's values (exports, memory, stack base, `fn` addresses, prefix/space/holders) without touching module state.
- `load()` installs them together with `loaded = true`, `aborted = undefined`, and `s.d = 0` in one synchronous step after its last await. This closes the window where `instantiate()` publishes `w` and a microtask queued before `load()` resumes calls in, panics, and has its abort cleared by `load()`'s `finally`.
- `unload()` and a refused load share one reset, ideally by moving the cold per-instance state (nursery cursor, token/drop/wake tables, lent counters, text streams, `fn`, prefix/space/holders) into one record that is replaced rather than cleared field by field. Hot-path bindings (`w`, `top`, `s.d`) stay module-level.
- Add a `tests/api.ts` case that panics in a call queued before `load()` resumes and checks the loaded instance stays aborted.
