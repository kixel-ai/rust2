# [L] Browser-only web/codecs crate over rust2-web-host

## Goal

Provide a browser-only `wasm32-wasip1` Rust crate at `web/codecs/` (`rust2-web-codecs`) built on `rust2-web-host` (zero `wasm-bindgen`, zero `web-sys`) that wraps the browser WebCodecs API (`VideoDecoder`, `VideoEncoder`, `AudioDecoder`, `AudioEncoder`, `EncodedVideoChunk`, `EncodedAudioChunk`) with poll-native / channel-like output queues and opaque zero-copy `JsHandle`-backed `VideoFrame` and `AudioData` handles (closed on `Drop`), verified in headless Chromium and Firefox.

Non-goals: wrapping native codecs (`kodecs`, `moq-video`, `moq-audio`) behind the same trait (browser WebCodecs operates on opaque GPU handles and stays browser-specific), copying decoded `VideoFrame` pixels into WASM linear memory by default, or shipping a software WebCodecs polyfill inside `rust2`.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ Port `kixelated/web-rs`'s `web-codecs` design into `rust2/web/codecs/` over `rust2-web-host` as a browser-only crate with opaque `JsHandle`-backed `VideoFrame`/`AudioData` handles, replacing the deleted dual-backend `web/kodecs` (`rust2-web`) (rejected: forcing browser WebCodecs and native `kodecs` behind one shared interface; keeping `web-codecs` on `wasm-bindgen`/`web-sys`).

Implementation:
- Wrap `VideoDecoder`/`VideoEncoder` and `AudioDecoder`/`AudioEncoder` with channel/poll-native split input/output handles (replacing WebCodecs callbacks with backpressure-aware Rust output queues), `isConfigSupported`, `configure`, `encode`/`decode`, `flush`, `reset`, and `close()` on `Drop`.
- Represent `VideoFrame` and `AudioData` as owned `JsHandle` wrappers (calling `.close()` on `Drop` so GPU textures never leak, exposing metadata getters like `codedWidth`/`codedHeight`/`timestamp`/`duration` and explicit `copyTo` only when CPU bytes are requested, and crossing zero-copy across `rust2-wasm` exports straight to JS `<canvas>` / WebGPU / `AudioWorklet` / `MediaStream`).
- Support all browser WebCodecs configs cleanly (H.264/HEVC/VP9/AV1, Opus/AAC, hardwareAcceleration, latencyMode, bitrate, scalabilityMode, colorSpace, alpha, avcC/Annex B descriptions) without artificial native-backend subsets.
- Verify in headless Chromium and Firefox: H.264/VP9/Opus encode and decode round-trips, `isConfigSupported`, `flush`, error state transitions, zero-copy `VideoFrame` handoff to JS, and deterministic resource cleanup on `Drop` and `unload()`.

## Required

- [Typed rust2-wasm Web host imports and opaque JS handles](/quest/m0/web/host.md) - provides `JsHandle`, host-import wiring, and async promise/callback bridging
