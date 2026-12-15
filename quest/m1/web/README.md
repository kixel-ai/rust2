# Web runtime, WASM capabilities, and TypeScript DX

## Goal

Upgrade `rust2`'s shipping web runtime (`unload()`, `+simd128`), `@rust2/std` TypeScript/Web Platform surface (`AbortSignal`, transferable byte typing, `Iterator.prototype`), and Web Streams adapters so Rust web packages beat hand-written JavaScript on browser interop and safety without forcing COOP/COEP headers or manual glue. (`std.scopedAsync` lives beside `std.scoped` in [ffi-ergonomics/ts-ergonomics.md](/quest/m2/ffi-ergonomics/ts-ergonomics.md).)

Non-goals: duplicating [ffi-native-surfaces/ts.md](/quest/m1/ffi-native-surfaces/ts.md), [ts-disposable-lint](/quest/m2/ts-disposable-lint.md), [ts-simplify](/quest/m4/ts-simplify/README.md), rust2-ts's [wasm-bindgen translation](/nightly/ts/README.md), [ts-ecosystem-watch](/quest/m3/ts-ecosystem-watch.md), the [crate-split benchmark](/bench/ffi/dom/README.md), auto-generated `<pkg>/worker` RPC proxies, Chrome DevTools Custom Formatters, template-literal IPv4/SocketAddr/URL smart constructors, speculative WASM feature spikes (`atomics`, `externref-strings`, `jspi`, `multi-memory`), Wasm `exnref` unwinding (kept on `panic=abort` with `unload()` recovery), WasmGC, Memory64, browser Component Model/WIT, or making COOP/COEP headers mandatory.

## Plan

Decided 2026-12-07 and amended 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep core consumer-facing web runtime and TypeScript DX work in `m1` (`unload()`, `+simd128`, `kio-timers`, `@rust2/std` ergonomics, and Web Streams adapters) and cut `worker-proxy`, `devtools`, template-literal parsers, and the four speculative `m2/web-spike-*` quests (callers who want off-main-thread WASM run the web module directly inside their own Worker; `.toString()`/`Debug` covers debugging; rejected: keeping `worker-proxy`, `devtools`, template-literal parsers, or the four WASM feature spikes; adopting `exnref` unwinding).

The shipping `wasm32-wasip1` route answers WASI imports in `rt.ts` with Web APIs.
Keep per-crate packages. Caller-sized relinking was dropped. The choice of a
JS WebTransport bridge or sans-I/O adapter for `moq-net` belongs in `moq`.

## Related

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - shared `@rust2/std` boundary contract
- [TypeScript safety lint rules](/quest/m2/ts-disposable-lint.md) - merged `no-floating-disposable`, `no-use-after-move`, and `no-aliased-mut-borrow` rules
- [Simplify rust2-ts](/quest/m4/ts-simplify/README.md) - DOM/Web-API translator sharing `@rust2/std`
