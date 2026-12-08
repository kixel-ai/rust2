# [L] Generate COOP/COEP-free worker proxy with transferable handoffs

## Goal

Generate a zero-boilerplate `<pkg>/worker` entry point alongside `web/` that hosts the `rust2-wasm` module inside a dedicated Web Worker with zero COOP/COEP header requirements, mirroring the module-per-type API asynchronously (`std.Call<T>`), transferring owned `Uint8Array<ArrayBuffer>` / `ReadableStream` / `MessagePort` payloads zero-copy across `postMessage`, forwarding `AbortSignal` / `std.Call.cancel()` cancellation to the Worker, supporting clean teardown and trap recovery via `unload()` / termination, and implementing `Symbol.asyncDispose` (`await using`) on Worker-hosted handles and Worker instances.

Non-goals: requiring `SharedArrayBuffer` or COOP/COEP headers (evaluated separately in [spike-atomics](/quest/m1/web/spike-atomics.md)), exposing synchronous blocking calls on the main thread, or adding manual `postMessage` schema config.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Generate a COOP/COEP-free `<pkg>/worker` proxy with transferable handoffs, paired with a separate opt-in `+atomics`/`Atomics.waitAsync` spike (rejected: Worker proxy only; requiring `+atomics`/COOP+COEP headers for all web packages).
- ✅ Implement `Symbol.asyncDispose` (`await using`) on Worker handles and Worker instances, keeping Rust `Drop` strictly on `Symbol.dispose` for same-realm handles (rejected: auto-wiring Rust `async fn close` methods).
- ✅ Keep `<pkg>/worker` in `m1` (rejected: deferring to `m2`).

Implementation and verification:

- Emit a self-contained Worker entrypoint and typed main-thread `<pkg>/worker` proxy sharing `@rust2/std` types (including `Owned`/`RefMut`/`Ref` nominal brands and `std.Call<T>` with `.withSignal(signal)`), preserving bundler compatibility (`new Worker(new URL("./worker.entry.js", import.meta.url), { type: "module" })`).
- Automatically detect and pass transferable `ArrayBuffer`s (`Uint8Array<ArrayBuffer>` owned inputs and returned byte copies) in `postMessage` transfer lists without extra copies; handle non-owning/shared slices safely by copying only when required.
- Support callbacks/closures and streaming (`values()` + `@rust2/std` Web Streams adapters) across the Worker boundary, forwarding cancellation cleanly into the Worker's `std.Call.cancel()`.
- On Worker panic/trap or `unload()` / `[Symbol.asyncDispose]()`, reject all in-flight calls cleanly, invalidate remote handle tokens, and terminate/restart the Worker cleanly.
- Test in headless Chromium and Firefox (plus Node/Deno/Bun Worker environments where applicable) and benchmark round-trip RPC latency and transferable 64 KiB / 1 MiB byte throughput against main-thread WASM.

## Required

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - settles the v1 TypeScript surface mirrored by `<pkg>/worker`
- [Add web module unload()](/quest/m1/web/unload.md) - aligns trap recovery and teardown semantics
- [Web Platform and TypeScript ergonomics in @rust2/std](/quest/m1/web/ts-platform-ergonomics.md) - provides `call.withSignal`, `Uint8Array<ArrayBuffer>`, Web Streams adapters, and `std.scopedAsync`
