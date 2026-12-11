# [S] Add web module unload() for panic recovery and test isolation

## Goal

Add `unload()` beside `load()` in `rust2-ffi`'s web binding (`index.ts` and `ffi/runtime/rt.ts`) so callers and tests can tear down an active or trapped `WebAssembly.Instance` cleanly and call `load()` again without reloading the page or Worker, while preserving the tree-shakable module-per-type free-function API on the default singleton.

Non-goals: adding a `createInstance(source)` bound namespace object beside `load()`, changing `AGENTS.md`'s `panic=abort` rule, or adopting WebAssembly `exnref` unwinding.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Keep module-per-type free functions on the default singleton, add `unload()` for panic recovery and test isolation, and use Web Workers for concurrent isolated instances (rejected: `createInstance(source)` returning a bound namespace object, which breaks tree-shaking parity with `rust2-ts`; keeping strict load-once singleton semantics).
- ✅ Drop WebAssembly `exnref` unwinding and rely on `unload()` followed by `load()` for panic recovery, keeping `AGENTS.md`'s `panic=abort` contract intact (rejected: spiking `exnref` first; committing to `exnref` now).
- ✅ `unload()` tears down unconditionally whenever no binding call frame is active: bump an instance generation counter so every stale instance-bound Wasm address fails loudly (for caller operations) or is skipped (for deferred GC/microtask work), reject pending `std.Call` promises, clear nursery/token/callback tables and abort state, and drop references to `WebAssembly.Instance` and `WebAssembly.Memory` for GC, refusing with an error while any binding call frame or active Rust call is on the stack (rejected: throwing when idle live handles or pending calls exist on a non-trapped module).

Implementation and verification:

- **Block re-entrant teardown during any active call frame or callback:** refuse `unload()` whenever `frames.length !== 0` (covering JS getters running during argument lowering after `enter()` and callbacks inside normal calls), whenever a live Rust call is on the stack (`s.d !== 0` while `aborted === undefined`), or whenever a JS-from-Rust callback is active via `rt.out()` (tracking callback depth in `rt.out()` with `try`/`finally` so callbacks invoked from Wasm finalizers like `collected` at `rt.ts:443`, which enter Wasm without `enter()` and temporarily lower `s.d` in `rt.out()` at `rt.ts:1149-1162`, also refuse `unload()`), while still allowing `unload()` after a trap unwound (`frames.length === 0`, callback depth `0`, `aborted !== undefined`).
- **Stamp instance generation on every retained Wasm address:** stamp the active generation onto `rt.Handle`, lent `std.Bytes`, returned `std.Waker` (`wakerGet` at `rt.ts:1197-1224`), all three `FinalizationRegistry` held values (`collected` at `rt.ts:443`, `unlent` at `rt.ts:883`, `wakers` at `rt.ts:1226`), and any queued microtask polls/wakes. Stale caller operations (`Handle`, `Bytes`, `Waker.wake`/`dispose`) throw a closed/unloaded error; stale finalizers and queued microtasks return immediately without calling into the reloaded instance's exports.
- **Distinct unload rejection for pending calls:** reject pending `std.Call` promises with a distinct unloaded `Error` (or the abort error with cause when tearing down after a trap), keeping `std.Cancelled` strictly for clean `cancel()` (`ffi/runtime/std.ts:167`).
- Export `unload(): void` from generated `web/index.ts`, resetting `loaded`, `loading`, `aborted`, `s.d`, scratch stack state (`top`, `big`, `held`, `lent`, `frames`), and `w` back to the pre-load proxy so a subsequent `await load(source)` succeeds cleanly.
- Update `ffi/README.md` and `ffi/surface/` snapshots for `unload()`.
- Test trap/panic -> `unload()` -> `load()` recovery, stale handle / lent `std.Bytes` / returned `std.Waker` use and GC finalization across reload, pending `std.Call` rejection, refusal inside argument-lowering getters, normal JS-from-Rust callbacks, and finalizer-invoked callbacks, and repeated `load()`/`unload()` cycles on Node, Deno, Bun, and headless browsers.
