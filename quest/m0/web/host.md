# [L] Typed rust2-wasm Web host imports, opaque JS handles, and async promise polling

## Goal

Give `rust2-wasm` (`wasm32-wasip1`, zero `wasm-bindgen`) a typed Web Platform host layer (`web/host/`, crate `rust2-web-host`, plus runtime support in `ffi/wasm/` and MIR reachability in `nightly/extract/src/wasm.rs`) so Rust crates running inside a `rust2-wasm` module can invoke typed browser host imports, hold and pass opaque JS handles (`JsHandle` backed by `rt.ts`'s token table, freed on `Drop` and invalidated on `unload()`), and poll JS `Promise`s as cancel-safe Rust `Future`s / `kio::Waiter` wakeups—with unused Web APIs tree-shaken out of the emitted JS glue by MIR reachability.

Non-goals: supporting `wasm-bindgen` or `web-sys` on `wasm32-wasip1`, exposing untyped `JsValue` / `Reflect` dynamic JS interop, bundling browser API implementations (`WebTransport`, `WebSocket`, `WebStreams`, `WebCodecs`, `postMessage`) inside this quest (those build on top in sibling crates), or adding external JS dependencies to `@rust2/std`.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Typed `rust2-wasm` Web host imports + opaque JS handles** extending `ffi/wasm/runtime/rt.ts`'s existing `inst.tokens` handle table and `ffi/wasm/runtime/clock.rs`'s `#[link(wasm_import_module = "rust2")]` pattern, tree-shaken by `nightly/extract/src/wasm.rs`'s MIR reachability walk (rejected: JS-implemented Rust transport traits in `moq` as a temporary Phase 1 bridge; general `js-sys`-style dynamic `JsValue`/Reflection interop; enabling `wasm-bindgen` on `wasm32-wasip1`).
- ✅ **Consolidate the `wasm32-wasip1` Web Platform crates under `rust2/web/`** (`web/host` here, then `web/streams`, `web/transport`, `web/codecs`, `web/message`), relying on `kio` and `rust2-wasm` futures instead of pulling in `web-async` (rejected: keeping host crates split across `kixelated/web-rs` and `moq-dev/web-transport`).

Implementation:
- **Host import contract (`ffi/wasm/`, `nightly/extract/src/wasm.rs`):**
  - Define a clean, versioned import module namespace (e.g. `rust2_web_*` or `rust2` host modules) for typed browser primitives that `web/*` crates declare via `#[link(wasm_import_module = "...")] unsafe extern "C"`.
  - Extend `nightly/extract/src/wasm.rs` so the MIR reachability walk records which `rust2-web` host import groups the exported crate actually reaches, refuses any unknown/unsupported host import at the caller's Rust span (keeping the `wasm-bindgen` refusal intact), and emits only the reached JS host shims in the generated `web/` binding (zero dead JS emitted for crates that don't use WebTransport/WebCodecs/etc.).
- **Opaque JS handles (`web/host/` + `ffi/wasm/runtime/rt.ts`):**
  - Expose a typed, non-copyable owned `JsHandle` (and lightweight `JsRef` borrow) in `rust2-web-host` backed by `rt.ts`'s `inst.tokens` table (`u32` token, `0` reserved for null/none), with `Drop` calling `rust2_free` (plus optional resource-close hook) and `unload()` invalidating every live handle cleanly.
  - Wire opaque `JsHandle` crossing through `rust2-ffi` / `rust2-wasm` (`ffi/ir/`, `ffi/js/`, `ffi/wasm/`) so a Rust `pub` API exported to JS can accept and return typed browser objects (`VideoFrame`, `AudioData`, `ReadableStream`, `WritableStream`, `OffscreenCanvas`, `MessagePort`, `WebTransport`) by token with zero linear-memory pixel/buffer copies, validating `instanceof` at the JS boundary.
- **Async JS Promise / event -> Rust poll bridging:**
  - Provide a cancel-safe poll primitive in `rust2-web-host` that attaches a `rust2_wake` callback (or `kio::Waiter` wake) to a JS `Promise` or event callback without leaking tokens on drop/cancel or re-entering Rust synchronously during a call, integrating with `ffi/wasm/runtime/clock.rs` so deadlines and microtask wakes compose cleanly.
- **Verification:**
  - Add a fixture crate exercising opaque handle round-trips, `instanceof` rejection on wrong JS objects, handle drop/reclamation, `unload()` teardown with pending promises, cancel-on-drop of in-flight promises, and MIR tree-shaking (confirming an export that doesn't reach a host module emits none of its JS shims, and an unsupported import fails at the Rust span).
  - Run across Node, Deno, Bun, and headless Chromium and Firefox.

## Related

- [Browser ReadableStream and WritableStream crate](/quest/m0/web/host-streams.md) - first consumer crate over `rust2-web-host`
- [Browser WebTransport, WebSocket, and fetch crate](/quest/m0/web/host-transport.md) - networking crate over `rust2-web-host`
- [Browser WebCodecs crate](/quest/m1/web-media/codecs.md) - Phase 2 zero-copy `VideoFrame`/`AudioData` handle consumer
- [Browser Worker and transferable message crate](/quest/m1/web-media/message.md) - Phase 2 transferable handle consumer
