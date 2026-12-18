# [S] Support AudioWorkletGlobalScope in @rust2/std and rust2-wasm

## Goal

Make `@rust2/std` and `rust2-wasm` instantiate and run synchronous pure-Rust DSP calls inside a browser `AudioWorkletGlobalScope` without missing-global errors, verified in a headless browser `AudioWorklet` integration test.

Non-goals: adding a Web-specific in-place `Float32Array` mutable-slice path ahead of [mut-containers](/quest/m1/ffi-rs/mut-containers.md), or adding `wasm32-wasip1` support to `moq-audio`/`sonora` in `moq-dev/moq`.

## Plan

Decided 2026-12-18 (maintainer, `/quest-import`): ✅ Plan runtime-only AudioWorklet compatibility — make `@rust2/std` (`ffi/js/runtime/std.ts`) and the Web Wasm runtime (`ffi/wasm/runtime/rt.ts`) lazy/safe when `AudioWorkletGlobalScope` globals (`TextEncoder`, `TextDecoder`, `performance`, `crypto`, `setTimeout`, `fetch`) are absent, and add a headless browser `AudioWorklet` integration test instantiating a shared `.wasm` module; leave `&mut [f32]` to [mut-containers](/quest/m1/ffi-rs/mut-containers.md) and `moq-audio`/`sonora` `wasm32-wasip1` support to `moq-dev/moq` (rejected: adding a Web-specific in-place `Float32Array` mutable-slice path ahead of `mut-containers.md`; closing as premature).

Note: `+simd128` is already default for `wasm32-wasip1` web builds, and `instantiate()` in `ffi/wasm/runtime/rt.ts` already accepts a pre-compiled `WebAssembly.Module`.

- **`ffi/js/runtime/std.ts`:** replace top-level eager `new TextEncoder()`, `TextEncoder.prototype.encode` binding, `new TextDecoder(...)` (`decoder` and `loose`), `TextDecoder.prototype.decode` binding (`std.ts:631-640`), and `AbortSignal.prototype` / `EventTarget.prototype` bindings (`abortedOf`, `reasonOf`, `listen`, `unlisten` at `std.ts:1027-1043`, since `AbortSignal` is absent in Firefox/WebKit `AudioWorkletGlobalScope`) with lazy initialization on first use, failing loudly if a caller invokes text or signal operations in a scope that lacks those globals.
- **`ffi/wasm/runtime/rt.ts`:**
  - Defer top-level `new TextEncoder()` / `new TextDecoder(...)` (`rt.ts:796-798`) and `instance()`'s eager `streams: [new TextDecoder(...), new TextDecoder(...)]` allocation (`rt.ts:2207`, called at module load `rt.ts:2214`, `reset()`, and `install()`) so importing and instantiating a pre-compiled `WebAssembly.Module` succeeds when `TextEncoder`/`TextDecoder` are absent.
  - Guard `URL` (`typeof URL === "function" && source instanceof URL`), `performance`, `crypto`, `setTimeout`/`clearTimeout`, and `fetch` lookups so absent globals do not throw at module load, instantiation, or synchronous DSP calls, while still failing loudly with a clear error if a WASI clock/random/timer/stdio/URL-fetch path is actually invoked in a scope without that global.
- **Headless browser `AudioWorklet` integration test:** add a test wired through `ffi/tests/browser.ts` and `ffi/tests/fixtures.rs` (`just ffi browsers`) using `OfflineAudioContext` + `audioWorklet.addModule(...)` that sends a pre-compiled `WebAssembly.Module` into an `AudioWorkletProcessor`, instantiates the generated web binding inside `AudioWorkletGlobalScope`, runs synchronous pure-Rust DSP calls over `Float32Array` audio blocks in `process()`, verifies output samples match native Rust, and checks clean `unload()`.
- **Verification:** run `just ffi browsers` in `.#bench` alongside existing web/Node/Deno/Bun checks and `@rust2/std` web freeze checks (`rust2-pack-std web` / `api_web_package`, updating `ffi/release/std/{web.d.ts,web.json}` with `UPDATE_EXPECT=1 just ffi test api_web_package` and bumping `ffi/release/std.json` if required).

## Hosts

- linux - headless browser `AudioWorklet` test runs through `ffi/tests/browser.ts` in the Linux `.#bench` shell
- nix - browser test suite uses the Nix `.#bench` dev shell

## Related

- [Mutable container handles](/quest/m1/ffi-rs/mut-containers.md) - owns reusable `&mut [T]` / `&mut Vec<T>` crossing for zero-churn in-place PCM buffers

## Closes

- [#2021](https://github.com/kixel-ai/rust2/issues/2021)
