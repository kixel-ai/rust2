# [M] Bind a dedicated Rust web types crate to WebCodecs

## Goal

A safe Rust caller can take a WebCodecs `EncodedVideoChunk`, read its metadata
and copy its payload in translated TypeScript. The JS object passes through
directly, with the same behavior as the Rust caller in a browser.

## Plan

✅ [December 11 maintainer decision](https://github.com/kixel-ai/rust2/pull/1625#issuecomment-7645486077).
Confine the browser binding exception to generic types with a direct web or JS
equivalent. Reject per-consumer bindings and private implementation substitutes.

Put `rust2-web` under `nightly/ts/web/` in rust2, beside the translator and its browser
tests. Start with a safe Rust surface over `web-sys`'s `EncodedVideoChunk`.
Reuse the [wasm-bindgen import lowering](/nightly/ts/src/lower/bindgen/mod.rs) for
the JS constructor, getters and `copyTo`. Keep checks and conversions in Rust.
Do not add a second import parser, a codec implementation or a moq dependency.
The existing web-codecs quest still owns translating its encoder and decoder
wrappers from source.

Exercise a caller in the [encoder fixture](/nightly/ts/fixtures/encoder/Cargo.toml)
using the same scripted chunks in translated JS and Rust via wasm-bindgen.
Compare key/delta kind, signed timestamp, optional duration, byte length,
payload, destination offsets and short-buffer exceptions. Check JS identity
on a pass-through and reject unsupported imports at their Rust spans. Run
the same path on a real browser chunk. No model storage or codec prerequisite.

## Related

- [DOM benchmark](/quest/m2/wasm/dom-boundary-bench.md) - WebCodecs chunk handoff
- [Model translation](/quest/m3/ts-model/README.md) - same safe-Rust boundary
