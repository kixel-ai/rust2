# [M] Measure Wasm size and startup for individual moq callers

## Goal

The codec caller and browser subscriber each have a measured cost for the Wasm their own binding calls require.

## Plan

Compare each unmodified package with caller-specific dead-code elimination from the same build. Try `wasm-metadce` with roots derived from the bundled application and generated binding, including ABI checks, allocation, callbacks, futures and disposal. Replay identical inputs through both builds, including cancellation and cleanup. Record total Brotli bytes, added build time and cold time to the first correct result in Chrome and Firefox. Account for indirect-table roots when explaining retained code.

## Closes

- [#1188](https://github.com/kixel-ai/rust2/issues/1188)

## Related

- [Translation routes](/quest/m2/wasm/routes.md) - compares ways to execute the binding benchmark. This measurement varies the retained Wasm within one route.
