# [M] Browser web/message Worker and transferable crate over rust2-web-host

## Goal

Provide a `wasm32-wasip1` Rust crate at `web/message/` (`rust2-web-message`) built on `rust2-web-host` (zero `wasm-bindgen`, zero `web-sys`) for typed `postMessage` serialization and transferable-object lists (`ArrayBuffer`, `MessagePort`, `ReadableStream`, `WritableStream`, `VideoFrame`, `AudioData`, `OffscreenCanvas`, `ImageBitmap`) across Web Workers and `AudioWorklet`s, verified in headless Chromium and Firefox.

Non-goals: auto-generating `<pkg>/worker` RPC proxies (previously rejected in `m0/web/README.md`), requiring SharedArrayBuffer/COOP/COEP headers, or depending on `wasm-bindgen`/`web-sys`.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ Port `kixelated/web-rs`'s `web-message` into `rust2/web/message/` over `rust2-web-host` in `m1` alongside `web/codecs` so `moq` can move browser media pipelines into Workers cleanly with zero pixel copies (rejected: keeping `web-message` on `wasm-bindgen`/`web-sys`).

Implementation:
- Define a typed `Message` trait (plus derive macro if warranted) that packs/unpacks Rust structs containing primitives, byte buffers, and `rust2-web-host` `JsHandle` transferables into structured-cloneable JS payloads and transfer lists.
- Support posting to and receiving from `Worker`, `DedicatedWorkerGlobalScope`, and `MessagePort` via poll-native receive queues with clean detachment/ownership transfer (consuming owned `JsHandle`s on transfer so Rust cannot use a detached handle after `postMessage`).
- Verify in headless Chromium and Firefox across real Worker `postMessage` round-trips transferring `ArrayBuffer`, `MessagePort`, `ReadableStream`, and `VideoFrame`/`OffscreenCanvas` handles, confirming source detachment and clean teardown on `Drop`/`unload()`.

## Required

- [Typed rust2-wasm Web host imports and opaque JS handles](/quest/m0/web/host.md) - provides `JsHandle`, host-import wiring, and event/promise wakeups
