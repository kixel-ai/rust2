# [M] Browser ReadableStream and WritableStream crate over rust2-web-host

## Goal

Provide a `wasm32-wasip1` Rust crate at `web/streams/` (`rust2-web-streams`) built on `rust2-web-host` (zero `wasm-bindgen`, zero `web-sys`) that wraps browser `ReadableStream` (including byte/BYOB streams) and `WritableStream` with poll-native (`poll_read`, `poll_write`, `poll_close`) and cancel-safe `async` `Reader`/`Writer` handles, closing/canceling streams on `Drop`.

Non-goals: `@rust2/std`'s JS-side Web Streams adapters for Rust streams exported to JS (owned by [web-streams.md](/quest/m0/web/web-streams.md)), or supporting `wasm-bindgen`/`wasm32-unknown-unknown`.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ Port the proven stream ergonomics of `kixelated/web-rs`'s `web-streams` into `rust2/web/streams/` over `rust2-web-host` (rejected: pulling `wasm-bindgen`/`web-sys` into `rust2-wasm`; maintaining `web-streams` in a separate repo).

Implementation:
- Wrap JS `ReadableStream`, `ReadableStreamDefaultReader`, `ReadableStreamBYOBReader`, `WritableStream`, and `WritableStreamDefaultWriter` via typed `rust2-web-host` imports and opaque `JsHandle`s.
- Model reads and writes as cancel-safe poll state machines (keeping the in-flight JS read/write promise subscribed across abandoned polls so no chunk is lost on `select!`/cancel, matching `web-transport-wasm` and `kixelated/web-rs` semantics) with thin `async` wrappers and `kio::Waiter` compatibility.
- Support both byte chunks (`Bytes` / `Uint8Array` copied directly into/out of linear memory once) and opaque `JsHandle` chunks (e.g. incoming `WebTransportBidirectionalStream` / `WebTransportReceiveStream` objects), plus `abort`/`cancel` with reason and clean lock release on `Drop`.
- Map JS stream errors (`TypeError`, `AbortError`, `WebTransportError` codes) into typed Rust `Error` values without panicking.
- Verify in Node, Deno, Bun, and headless Chromium and Firefox: streaming payloads, backpressure (`ready` promise), BYOB reads, early drop canceling the underlying stream, error propagation, and zero leaked host tokens after `Drop` and `unload()`.

## Required

- [Typed rust2-wasm Web host imports and opaque JS handles](/quest/m0/web/host.md) - provides `JsHandle`, host-import registration, and cancel-safe JS promise polling
