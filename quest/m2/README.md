# m2: research and post-v1

## Goal

Research with a named consumer and non-blocking post-v1 improvements:
- [rust2-wasm](/quest/m2/wasm/README.md) (crate-split `dom-boundary-bench` and caller-sized relinking decision), four 2026 WASM feature spikes (`web-spike-*`), and [ts-wasm-bindgen](/quest/m2/ts-wasm-bindgen.md) (`web-rs`/`web-codecs` translation).
- [Prebuilt `rust2-ts` releases](/quest/m2/ts-release/README.md), plus shared [driver-launcher-sysroot](/quest/m2/driver-launcher-sysroot.md), [release-multi-workspace](/quest/m2/release-multi-workspace.md), and [release-api-diff](/quest/m2/release-api-diff.md).
- [rust2-lean](/driver/lean/README.md) (MIR-to-Lean 4 extraction, proof auditor, and differential fuzzer for `moq` and `kio`).
- [rust-lite](/quest/m2/rust-lite/README.md) (dev-erased collections, zero-`syn` reflection, and boundary/poll-first linting), [mir-vm](/quest/m2/mir-vm/README.md) (direct MIR VM and safe no-borrowck tier for `vango`), nightly/speculative `vango-*` tracks (`vango-elf-splicing`, `vango-surgical-overlay`, `vango-dedup-lib-test`, `vango-proc-macro-elision`, `vango-affected-tests`, `vango-tailscale-seeds`), and [nix-release-bridge](/quest/m2/nix-release-bridge.md).
- Non-ABI FFI follow-ups (`ffi-callback-borrowed-object`, `ffi-dart-future-exit-leak`, `ffi-disjoint-refmut-threads`, `ffi-hash-collection-eq`, `frame-delivery`, and parked `private-field-value` on draft PR `#1133`).

## Plan

- Measure before building or committing to new ABI/compiler machinery: each spike records its evidence in `bench/ffi/` or `bench/build/` and rescopes or drops follow-up work.
- `rust2-ts` targets browsers (correctness, then speed, then tree-shaken minified size; solid `@rust2/std` boundary types). Native JS runtimes (Node, Bun, Deno) use `rust2-ffi`'s Node-API addon and serve only as V8/JSC proxies for browser measurements.
- `rust2-ts` stays as the pure safe-Rust DOM/Web-API translator alongside `rust2-wasm` for compute/`unsafe` crates (the old 2026-11-09 kill-switch was retired on 2026-12-10); `m2/ts-release` waits only on `m1/ts-simplify` code cleanup, while `driver-launcher-sysroot` and `release-multi-workspace` run independently.
