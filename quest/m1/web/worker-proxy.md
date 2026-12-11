# [L] Generate COOP/COEP-free worker proxy with transferable handoffs

## Goal

Generate a zero-boilerplate `<pkg>/worker` entry point alongside `web/` that hosts the `rust2-wasm` module inside a dedicated Web Worker with zero COOP/COEP header requirements, mirroring the module-per-type API asynchronously (`std.Call<T>`), transferring returned owned byte buffers and caller-consented input buffers zero-copy across `postMessage`, proxying streams across the Worker boundary, forwarding `AbortSignal` / `std.Call.cancel()` cancellation to the Worker, supporting clean teardown and trap recovery via `unload()` / termination, and implementing `Symbol.asyncDispose` (`await using`) on Worker-hosted handles and Worker instances.

Non-goals: requiring `SharedArrayBuffer` or COOP/COEP headers (evaluated separately in [spike-atomics](/quest/m2/web-spike-atomics.md)), exposing synchronous blocking calls on the main thread, silently detaching ordinary caller input buffers, supporting synchronous caller-realm callbacks without stack suspension or shared memory, or adding manual `postMessage` schema config.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Generate a COOP/COEP-free `<pkg>/worker` proxy with transferable handoffs, paired with a separate opt-in `+atomics`/`Atomics.waitAsync` spike (rejected: Worker proxy only; requiring `+atomics`/COOP+COEP headers for all web packages).
- ✅ Implement `Symbol.asyncDispose` (`await using`) on Worker handles and Worker instances, keeping Rust `Drop` strictly on `Symbol.dispose` for same-realm handles (rejected: synchronous-only drop or auto-wiring Rust `async fn close` methods).
- ✅ Keep `<pkg>/worker` in `m1` (rejected: deferring to `m2`).

Implementation and verification:

- Emit a self-contained Worker entrypoint and typed main-thread `<pkg>/worker` proxy sharing `@rust2/std` types (including `Owned`/`RefMut`/`Ref` nominal brands and `std.Call<T>` with `.withSignal(signal)`), preserving bundler compatibility (`new Worker(new URL("./worker.entry.js", import.meta.url), { type: "module" })`).
- **Explicit input transfer consent:** copy ordinary input `Uint8Array`s across `postMessage` so caller buffers (such as `head` in `ffi/moq/moq.ts:299-309`) are never silently detached; transfer an input `ArrayBuffer` zero-copy only when the caller explicitly consents to detach it (via an explicit `std.transfer(buf)` handoff wrapper), and transfer returned owned `Uint8Array<ArrayBuffer>` buffers zero-copy from the Worker back to the main thread.
- **Synchronous caller-realm callbacks excluded:** on the COOP/COEP-free path, the Worker cannot block a synchronous Wasm stack waiting on a main-thread `postMessage` reply (as Rust `filter` predicates in `ffi/fixtures/api/src/lib.rs:2582-2589` or synchronous `std_foreign_reader` require). Refuse exports taking synchronous caller-realm callbacks, traits, or synchronous readers in `<pkg>/worker` at their source spans until stack suspension ([spike-jspi](/quest/m2/web-spike-jspi.md)) or shared-memory threads ([spike-atomics](/quest/m2/web-spike-atomics.md)) support them; keep async/one-way operations (`Promise`/future inputs, wakers, cancellation, and proxied streams).
- **Proxied streams:** proxy `values()` and `@rust2/std` Web Streams adapters across the Worker boundary (reserving the zero-copy cross-Worker guarantee for explicit `ArrayBuffer` handoffs and returned owned byte buffers, not browser `ReadableStream` transfer which copies chunks and drops BYOB), forwarding cancellation cleanly into the Worker's `std.Call.cancel()`.
- On Worker panic/trap or `unload()` / `[Symbol.asyncDispose]()`, reject all in-flight calls with an unloaded/aborted error, invalidate remote handle tokens, and terminate/restart the Worker cleanly.
- Test in headless Chromium and Firefox (plus Node/Deno/Bun Worker environments where applicable) and benchmark round-trip RPC latency and transferable 64 KiB / 1 MiB byte throughput against main-thread WASM.

## Required

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - settles the v1 TypeScript surface mirrored by `<pkg>/worker`
- [Add web module unload()](/quest/m1/web/unload.md) - aligns trap recovery and teardown semantics
- [Core Web Platform and TypeScript boundary ergonomics](/quest/m1/web/ts-platform-ergonomics.md) - provides `call.withSignal`, `Uint8Array<ArrayBuffer>`, and `std.scopedAsync`
- [Web Streams adapters and template-literal smart constructors](/quest/m1/web/web-streams-and-literals.md) - provides Web Streams adapters proxied across the Worker boundary
