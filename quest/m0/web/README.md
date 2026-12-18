# Web runtime, WASM host platform, and moq browser cutover

## Goal

Ship `rust2-wasm` (`wasm32-wasip1`, zero `wasm-bindgen`) as a complete browser platform for `moq`'s Phase 1 JS-port retirement (~95k LOC across `js/{net,qmux,hang,json,msf,e2ee,auth,stats,clock}`): typed MIR-tree-shaken Web host imports and opaque JS handles (`rust2-web-host`), browser `ReadableStream`/`WritableStream` and `WebTransport`/`WebSocket`/`fetch` crates under `rust2/web/`, per-crate npm package families sharing one `.wasm` module, ABI-2 `@rust2/std` (`Ref`/`RefMut`/`ReadonlyBytes`, sealed `Str` UTF-8, `AbortSignal`, Web Streams adapters), retirement of `web/kodecs` and `web/zlib`, and an end-to-end Chromium/Firefox `moq` browser gate. (`std.scopedAsync` lives beside `std.scoped` in [ffi-ergonomics/ts-ergonomics.md](/quest/m2/ffi-ergonomics/ts-ergonomics.md); Phase 2 browser media/Worker crates live in [web-media](/quest/m1/web-media/README.md).)

Non-goals: supporting `wasm-bindgen` or `web-sys` on `wasm32-wasip1`, exposing untyped `JsValue`/`Reflect` dynamic JS interop, unifying browser WebCodecs and native codecs behind one interface, duplicating [ts-disposable-lint](/quest/m2/ts-disposable-lint.md), [ts-simplify](/quest/m4/ts-simplify/README.md), rust2-ts's [wasm-bindgen translation](/nightly/ts/README.md), [ts-ecosystem-watch](/quest/m3/ts-ecosystem-watch.md), the [crate-split benchmark](/bench/ffi/dom/README.md), auto-generated `<pkg>/worker` RPC proxies, Chrome DevTools Custom Formatters, template-literal IPv4/SocketAddr/URL smart constructors, speculative WASM feature spikes (`atomics`, `externref-strings`, `jspi`, `multi-memory`), Wasm `exnref` unwinding (kept on `panic=abort` with `unload()` recovery), WasmGC, Memory64, browser Component Model/WIT, or making COOP/COEP headers mandatory.

## Plan

Decided 2026-12-07 and amended 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep core consumer-facing web runtime and TypeScript DX work (`unload()`, `+simd128`, `kio-timers`, `@rust2/std` ergonomics, and Web Streams adapters) and cut `worker-proxy`, `devtools`, template-literal parsers, and the four speculative `m2/web-spike-*` quests (callers who want off-main-thread WASM run the web module directly inside their own Worker; `.toString()`/`Debug` covers debugging; rejected: keeping `worker-proxy`, `devtools`, template-literal parsers, or the four WASM feature spikes; adopting `exnref` unwinding).

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Goal & prioritization:** promote the Phase 1 `rust2-wasm`-for-`moq` critical path (including the TypeScript `std_ref` surface, `@rust2/std` platform ergonomics, Web Streams adapters, sealed `Str` UTF-8, browser host crates, web crate families, legacy web crate retirement, and end-to-end `moq` browser integration) into `m0` so it runs immediately ahead of non-web FFI targets, `rust-wire`, `vango`, and `rust2-release` so `moq` can retire its ~95k LOC JS protocol port first; place Phase 2 (`web/codecs` and `web/message` for ~26k LOC `watch`/`publish`) in [m1/web-media](/quest/m1/web-media/README.md) behind Phase 1 (rejected: protocol-only permanently excluding `web-rs`; promoting Phase 2 into `m0`; keeping in `m1` or `m0-wasm`).
- ✅ **Browser-API integration:** extend `ffi/wasm/runtime/rt.ts`'s token table and `ffi/wasm/runtime/clock.rs`'s host-import pattern with typed `rust2-wasm` Web host imports + opaque JS handles, tree-shaken by `nightly/extract/src/wasm.rs`'s MIR reachability walk, with zero `wasm-bindgen` and zero `JsValue`/Reflection (rejected: temporary TS transport trait bridge in `moq`; `js-sys`-style dynamic JS interop).
- ✅ **Crate consolidation:** consolidate the `wasm32-wasip1` Web Platform crates under `rust2/web/` (`web/host`, `web/streams`, `web/transport` [WebTransport/WebSocket/fetch], plus Phase 2 `web/codecs` and `web/message`; rely on `kio`/`rust2-wasm` futures instead of `web-async`) tested in `rust2` CI (rejected: keeping `web-transport` or `web-rs` split across repos).
- ✅ **Multi-crate web packaging:** extend `rust2-ffi` crate families to `web/` so one shared `.wasm` module backs per-crate npm/TS entrypoints sharing one linear memory and handle space (rejected: monolithic `@moq/wasm` with hand-written re-export wrappers in `moq`; standalone `.wasm` per crate).
- ✅ **Retire `web/kodecs` and `web/zlib`:** delete `web/kodecs` (`rust2-web`, wrong lowest-common-denominator native+web codec abstraction) in favor of browser-only `web/codecs`, and delete `web/zlib` (`rust2-zlib`, unneeded because `wasm32-wasip1` compiles `zlib-rs` natively inside `moq-net`) (rejected: unifying into `web/kodecs`; keeping `web/kodecs` or `web/zlib` in `m4`).

The shipping `wasm32-wasip1` route answers WASI and typed `rust2-web` host imports in `rt.ts` with Web APIs.

## Related

- [Phase 2 browser media and Worker crates](/quest/m1/web-media/README.md) - browser-only `web/codecs` and `web/message` over `rust2-web-host`
- [TypeScript safety lint rules](/quest/m2/ts-disposable-lint.md) - merged `no-floating-disposable`, `no-use-after-move`, and `no-aliased-mut-borrow` rules
- [Simplify rust2-ts](/quest/m4/ts-simplify/README.md) - DOM/Web-API translator sharing `@rust2/std`
- [moq-dev/moq#12466](https://github.com/moq-dev/moq/issues/12466) - downstream `moq` crate readiness and JS protocol port retirement
