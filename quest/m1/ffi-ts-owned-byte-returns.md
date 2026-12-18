# [S] Type returned owned byte arrays as ArrayBuffer-backed Uint8Array

## Goal

Emit `Uint8Array<ArrayBuffer>` for generated TypeScript owned byte-array output positions whose runtime lift returns a fresh `ArrayBuffer`-backed copy while keeping input parameters broad `Uint8Array`, verified with strict `BufferSource` and `postMessage` transfer-list tests.

Non-goals: narrowing all numeric typed arrays (`Int32Array`, `Float32Array`, etc.), splitting shared record or enum type declarations by direction, changing borrowed `std.ReadonlyBytes` or owned `std.Bytes` handles, or deferring this work into [ts-ergonomics](/quest/m2/ffi-ergonomics/ts-ergonomics.md).

## Plan

Decided 2026-12-18 (maintainer, `/quest-import`): ✅ Plan output-position owned byte arrays only — introduce position-aware output typing in `ffi/js/src/lib.rs` so owned byte-array returns (direct returns and `Option`/`Result`/`Promise`/tuple/array wrappers outside shared record/enum declarations) emit `Uint8Array<ArrayBuffer>`, while input parameters keep broad `Uint8Array` and borrowed `ReadonlyBytes` / `std.Bytes` stay unchanged, pinned with strict `BufferSource` and `postMessage` transfer-list tests in `ffi/tests/ts_surface.ts` and updated surface snapshots (rejected: narrowing all numeric typed arrays; splitting shared record/enum types by direction; deferring into `ts-ergonomics.md`).

- **Audit runtime lifts first:** verify every Web and Node output path in `ffi/js/src/lib.rs` (and `ffi/wasm/runtime/rt.ts` / `ffi/node/runtime/rt.node.ts`) that lifts owned byte arrays (`[u8; N]`, owned byte slices/vecs where returned as `Uint8Array`) allocates a fresh standalone `ArrayBuffer`-backed copy (`rt.mem().slice(...)` or equivalent) rather than aliasing Wasm linear memory or a shared Node slab.
- **Position-aware output typing in `ffi/js/src/lib.rs`:** keep `tt()` emitting broad `Uint8Array` for parameters and shared record/enum fields, and add an output-position type formatter for direct owned byte-array returns and wrapper outputs (`Option`, `Result`, `Promise`/`std.Call`, tuples, arrays/lists) that do not reuse a shared record/enum declaration, emitting `Uint8Array<ArrayBuffer>`. Keep `std.ReadonlyBytes` and `std.Bytes` unchanged (preserving [PR #2008](https://github.com/kixel-ai/rust2/pull/2008) and [PR #1689](https://github.com/kixel-ai/rust2/pull/1689)).
- **Tests and snapshots:**
  - Add compile-time checks in `ffi/tests/ts_surface.ts` verifying returned owned byte arrays pass directly to `BufferSource` APIs and `[ret.buffer]` transfer lists without casts, while input parameters still accept `Uint8Array<SharedArrayBuffer>` / `ArrayBufferLike` views and borrowed `std.ReadonlyBytes` remains rejected as `BufferSource`.
  - Add a runtime check verifying transferring a returned copy's `.buffer` detaches only that returned copy and never Wasm linear memory or a Node buffer slab.
  - Regenerate and verify TypeScript surface snapshots (`api_surface`, `just ffi moq-c --check-surface`) and run Web/Node differential and package checks (`api_web`, `api_node`, `api_web_package`).

## Related

- [Rewrite rust2-node as a direct native Node-API binding](/quest/m1/node-native-api.md) - native Node-API `.d.ts` emission should preserve this output-position `Uint8Array<ArrayBuffer>` contract

## Closes

- [#2009](https://github.com/kixel-ai/rust2/issues/2009)
