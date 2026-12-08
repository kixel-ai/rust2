# Web runtime, modern WASM capabilities, Worker bindings, and TypeScript DX

## Goal

Upgrade `rust2`'s web runtime, WASM compilation and ABI capabilities, off-main-thread Worker bindings, DevTools diagnostics, and TypeScript safety surface so Rust web packages beat hand-written JavaScript on browser interop, debuggability, and safety without forcing COOP/COEP headers or manual glue.

Non-goals: duplicating existing `m1`/`m2`/`m3` quests ([kio-timers](/quest/m2/wasm/kio-timers.md), [ffi-native-surfaces/ts.md](/quest/m1/ffi-native-surfaces/ts.md), [ts-disposable-lint](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md), [ts-simplify](/quest/m1/ts-simplify/README.md), [ts-wasm-bindgen](/quest/m3/ts-wasm-bindgen/README.md), [ts-ecosystem-watch](/quest/m3/ts-ecosystem-watch.md), and the caller-sized relinking decision gated on [the WASM gate](/quest/m2/wasm/README.md)), Wasm `exnref` unwinding (kept on `panic=abort` with `unload()` recovery), WasmGC, Memory64, browser Component Model/WIT, or making COOP/COEP headers mandatory.

## Related

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - shared `@rust2/std` boundary contract
- [Ship a no-floating-disposable lint rule](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md) - base TypeScript resource-disposal lint rule
- [Simplify rust2-ts](/quest/m1/ts-simplify/README.md) - DOM/Web-API translator sharing `@rust2/std`
- [rust2-wasm](/quest/m2/wasm/README.md) - browser gate and caller-sized relinking decision
