# m2: research and post-v1

## Goal

Research with a named consumer and non-blocking post-v1 improvements:
- [ts-simplify](/quest/m2/ts-simplify/README.md) (aligning `rust2-ts` crate boundaries with `@rust2/std` ABI 2, gated on [dom-boundary-bench](/quest/m1/wasm/dom-boundary-bench.md)) and [prebuilt `rust2-ts` releases](/quest/m2/ts-release/README.md), plus shared [release-multi-workspace](/quest/m2/release-multi-workspace.md) and [release-api-diff](/quest/m2/release-api-diff.md).
- [mir-vm](/quest/m2/mir-vm/README.md) Stage 1 (direct MIR VM and safe no-borrowck tier for `vango`), remaining `vango` follow-ups (`vango-wasm-proc-macros`, `vango-tailscale-seeds`), and [nix-release-gap](/quest/m2/nix-release-gap.md).
- Non-ABI FFI follow-ups ([ts-disposable-lint](/quest/m2/ts-disposable-lint.md), `ffi-callback-borrowed-object`, `frame-delivery`, and waiting `private-field-value` on draft PR `#1133`).

## Plan

- Measure before building or committing to new ABI/compiler machinery: each spike records its evidence in `bench/ffi/` or `bench/build/` and rescopes or drops follow-up work.
- `rust2-ts` targets browsers (correctness, then speed, then tree-shaken minified size; solid `@rust2/std` boundary types). Native JS runtimes (Node, Bun, Deno) use `rust2-ffi`'s Node-API addon and serve only as V8/JSC proxies for browser measurements.
- Further `rust2-ts` boundary and release work (`ts-simplify`, `ts-release`) waits on [dom-boundary-bench](/quest/m1/wasm/dom-boundary-bench.md) in `m1`, while `release-multi-workspace` runs independently.
