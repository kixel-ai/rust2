# Rust-native web types with native and web backends

## Goal

`rust2-web` gives safe Rust idiomatic types for the web APIs consumers need,
starting with WebCodecs. The API has no `JsValue` and no JS-shaped calls, and
the same caller code runs on native targets and in the browser. On native
targets, safe-Rust codecs implement it. In the browser, it calls the browser
API directly, both as wasm-bindgen WASM and as [rust2-ts](/nightly/ts/README.md)'s
TypeScript.

Non-goals:
- Replacing `web-sys`/`js-sys` support. Stock crates over them, such as
  web-rs's `web-codecs`, keep translating from source
  ([#1655](https://github.com/kixel-ai/rust2/pull/1655)).
- Native hardware codecs (VideoToolbox, Media Foundation, VA-API, NVENC,
  MediaCodec). `moq-video` keeps its own.
- A codec in WASM or TypeScript, and exporting the crate through `rust2-ffi`.
- Migrating any moq crate.

## Plan

✅ Decided 2026-12-12 by the maintainer, replacing the 2026-12-11 plan of a
web-only wrapper over `web-sys`. A pre-start advisor proposed dropping the
crate, because [#1655](https://github.com/kixel-ai/rust2/pull/1655) already
translates stock `web-codecs` over `web-sys`. The maintainer rejected that:
"No I want to make a more opinionated version. I hate dealing with JS types
directly in Rust. We can support web_sys and js_sys too, but we should have
another option that is Rust native. Like we would have a native
implementation for all of these, instead of being web only." The rejected
options were dropping the crate and keeping the web-only wrapper.

**Crate.** Put `rust2-web` at `web/` in the stable root workspace, not under
`nightly/`, because consumers build it with stable Rust. It is
`#![forbid(unsafe_code)]`. It follows the pattern of
[moq-dev/web-transport](https://github.com/moq-dev/web-transport): one
platform-selected API whose backend is chosen by `cfg(target_family = "wasm")`.
rust2-ts translates for `wasm32-unknown-unknown`, so it picks the web backend
with no config. Each backend's dependencies are target-gated, so a native build
never pulls in wasm-bindgen and a WASM build never pulls in a codec. When the
crate graduates to its own repository, follow the charter in
[the questline](/quest/README.md).

**Shape.** Use short module-scoped names:
`video::{Chunk, Frame, Decoder, Decoded, DecoderConfig, Encoder, Encoded, EncoderConfig}`
and the same set under `audio::`, where `audio::Data` stands for `AudioData`.
Reuse web-codecs' proven split:
- `Config::build()` returns an input handle plus an output stream.
- Outputs come from poll-first `poll_next`, with an `async fn next` on top.
  Waits and queues use `kio` on both backends.
- Dropping a handle closes it. There is no `close()`.

Values are plain Rust:
- A chunk's payload is `Bytes`.
- `ChunkType` is an enum.
- Durations are `Option<Duration>`.
- Codecs are a `#[non_exhaustive]` enum with typed parameters, such as H.264
  profile, constraints and level. The enum renders to the WebCodecs codec
  string and parses from it.

`Timestamp` is a microsecond newtype limited to JS's safe integer range on
every backend. Out-of-range input fails once, at construction, so both backends
accept exactly the same values. `Error` is an enum of the WebCodecs failure
kinds (`NotSupported`, `InvalidState`, `Data`, `Range`, `Quota`), and both
backends report the same variant for the same input. Codec support is a runtime
capability, as it already is across browsers. `Config::is_supported` answers
it, and `build` fails with `NotSupported`. A missing API item is a compile
error.

**Native backend.** It is safe Rust from
[moq-dev/kodecs](https://github.com/moq-dev/kodecs), so it runs on every
native platform with no system library and no per-platform refusal:
- `kodecs-h264` decodes through High profile and encodes Constrained Baseline.
- `kodecs-opus` handles audio.

Native work runs inline on the calling thread and queues its outputs. Move it
to a worker thread only after measurement shows it is needed. File problems on
kodecs as issues there.

**Web backend.** The crate declares its own `#[wasm_bindgen]` imports for the
WebCodecs classes it calls. `web-sys` gates WebCodecs behind
`--cfg=web_sys_unstable_apis`, and that consumer flag is a configless gap. The
rejected option was depending on `web-sys`'s unstable bindings. rust2-ts lowers
any crate's imports to direct browser calls, with no `ts.toml`, no `[bind]`
and no special case for this crate. A `Frame` or `Data` holds its browser
object and closes it on drop.

Interop with `web-sys` comes as conversions to and from its WebCodecs types,
compiled only under the same `web_sys_unstable_apis` cfg that makes those types
exist. A caller already on `web-sys` can hand objects across, and nobody else
pays for it.

**Differential harness.** `rust2-web-harness` is a `publish = false` crate at
`web/harness/`. It runs scripted cases and prints one report:
- Merge gate: `cargo test` runs it natively and compares the report with
  `web/harness/expected/`.
- Nightly Chromium (the bench shell): `nightly/ts/fixtures/web` runs the same
  harness in the browser, both translated by rust2-ts and as a wasm-bindgen
  cdylib. Both builds must print the same expected report. The fixture is
  configless from the start.
- Merge gate: a snapshot of the translated TypeScript is checked, as
  `encoder_snapshot` already is.

Every report line is a fact both backends must share. Two kinds of facts can
differ between backends, and each is reported separately:
- Which configs a backend supports.
- Encoder output bytes, which only the two browser builds must match.

Fix any native/translated/wasm-bindgen difference in the layer that causes it.
Do not paper over it in the report.

## Waiting

- Maintainer: Where should the Rust-native web types crate live? The plan
  assumes the first option. web-rs's `web-codecs` already has the opinionated
  shape this plan reuses, but it is web-only.
  - New `rust2-web` crate at `web/` in rust2 (Recommended) - a crate change,
    the rust2-ts gaps it exposes, and its three-way differential all land in
    one PR and one merge gate. It graduates to its own repository later, as
    the charter does for every project here.
  - Add native backends to `web-codecs` as 0.4 in kixelated/web-rs - this
    avoids a second crate for the same purpose, but each rust2-ts fix needs a
    cross-repo pin bump, and web-rs's CI cannot run the translated build.

## Related

- [Configless rust2-ts](/quest/m3/ts-configless.md) - the harness fixture needs no `ts.toml`
- [Model translation](/quest/m3/ts-model/README.md) - same safe-Rust boundary for generic web types
- [DOM benchmark](/quest/m2/wasm/dom-boundary-bench.md) - WebCodecs chunk handoff
