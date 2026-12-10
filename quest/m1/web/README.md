# Web runtime, WASM capabilities, Worker bindings, and TypeScript DX

## Goal

Upgrade `rust2`'s shipping web runtime (`unload()`, `+simd128`, `kio-timers`), off-main-thread Worker bindings (`<pkg>/worker`), DevTools diagnostics, and `@rust2/std` TypeScript/Web Platform surface so Rust web packages beat hand-written JavaScript on browser interop, debuggability, and safety without forcing COOP/COEP headers or manual glue.

Non-goals: duplicating [ffi-native-surfaces/ts.md](/quest/m1/ffi-native-surfaces/ts.md), [ts-disposable-lint](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md), [ts-simplify](/quest/m1/ts-simplify/README.md), [ts-wasm-bindgen](/quest/m2/ts-wasm-bindgen.md), [ts-ecosystem-watch](/quest/m3/ts-ecosystem-watch.md), the caller-sized relinking and crate-split benchmark in [m2/wasm](/quest/m2/wasm/README.md), Wasm `exnref` unwinding (kept on `panic=abort` with `unload()` recovery), WasmGC, Memory64, browser Component Model/WIT, or making COOP/COEP headers mandatory.

## Plan

Decided 2026-12-07 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep consumer-facing web runtime and TypeScript DX work in `m1` (`unload()`, `+simd128`, `kio-timers` promoted from `m2/wasm`, DevTools formatters and leak attribution, `@rust2/std` ergonomics + Web Streams, and COOP/COEP-free `<pkg>/worker`), while moving the four pure go/no-go WASM feature spikes (`web-spike-atomics`, `web-spike-externref-strings`, `web-spike-jspi`, `web-spike-multi-memory`) to `m2` and merging `ts-move-alias-lint` into [ts-disposable-lint](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md) (rejected: keeping speculative spikes in `m1`; keeping `kio-timers` panic fix in `m2`; adopting `exnref` unwinding).

## Related

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - shared `@rust2/std` boundary contract
- [TypeScript safety lint rules](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md) - merged `no-floating-disposable`, `no-use-after-move`, and `no-aliased-mut-borrow` rules
- [Simplify rust2-ts](/quest/m1/ts-simplify/README.md) - DOM/Web-API translator sharing `@rust2/std`
- [rust2-wasm](/quest/m2/wasm/README.md) - crate-split benchmark and caller-sized relinking decision
