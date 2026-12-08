# [S] Add web module unload() for panic recovery and test isolation

## Goal

Add `unload()` beside `load()` in `rust2-ffi`'s web binding (`index.ts` and `ffi/runtime/rt.ts`) so callers and tests can tear down an active or trapped `WebAssembly.Instance` cleanly and call `load()` again without reloading the page or Worker, while preserving the tree-shakable module-per-type free-function API on the default singleton.

Non-goals: adding a `createInstance(source)` bound namespace object beside `load()`, changing `AGENTS.md`'s `panic=abort` rule, or adopting WebAssembly `exnref` unwinding.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Keep module-per-type free functions on the default singleton, add `unload()` for panic recovery and test isolation, and use Web Workers for concurrent isolated instances (rejected: `createInstance(source)` returning a bound namespace object, which breaks tree-shaking parity with `rust2-ts`; keeping strict load-once singleton semantics).
- ✅ Drop WebAssembly `exnref` unwinding and rely on `unload()` followed by `load()` for panic recovery, keeping `AGENTS.md`'s `panic=abort` contract intact (rejected: spiking `exnref` first; committing to `exnref` recoverable panics now).
- ✅ `unload()` tears down unconditionally outside an active re-entrant JS-from-Rust callback: bump an instance generation counter (making every stale `rt.Handle` and lent `std.Bytes` fail loudly with closed errors), reject all pending `std.Call` promises with `std.Cancelled`, clear nursery/token/callback tables and abort state, and drop references to `WebAssembly.Instance` and `WebAssembly.Memory` for GC, refusing with an error if called synchronously inside an active JS-from-Rust callback (rejected: throwing when live handles or pending calls exist on a non-trapped module).

Implementation and verification:

- Track active instance generation in `ffi/runtime/rt.ts` (stamped into `rt.Handle` and lent `std.Bytes` state, and checked alongside closed state with negligible hot-path cost) plus a re-entrancy depth counter for JS-from-Rust callbacks (`closure`, trait method, reader, waker).
- Export `unload(): void` from generated `web/index.ts`, resetting `loaded`, `loading`, `aborted`, scratch stack state, and `w` back to the pre-load proxy so a subsequent `await load(source)` succeeds cleanly.
- Update `ffi/README.md` and `ffi/surface/` snapshots for `unload()`.
- Test trap/panic -> `unload()` -> `load()` recovery, stale handle and lent `std.Bytes` reads/disposals after `unload()`, pending `std.Call` rejection with `std.Cancelled`, re-entrant callback refusal, and repeated `load()`/`unload()` cycles on Node, Deno, Bun, and headless browsers.
