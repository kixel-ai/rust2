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
- Native hardware codecs. Platform codecs (VideoToolbox, Media Foundation,
  MediaCodec) are out entirely. kodecs' Linux-only `kodecs-vaapi` and
  `kodecs-nvenc` wait until a caller needs hardware, and `moq-video` keeps
  its own.
- A codec in the browser build, and exporting the crate through `rust2-ffi`.
  WASI builds take the native backend, codecs included.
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
platform-selected API.
- The web backend is selected by
  `cfg(all(target_family = "wasm", target_os = "unknown"))`. rust2-ts
  translates for `wasm32-unknown-unknown`, so it picks the web backend with no
  config.
- Every other target, including WASI, gets the native backend.
- Each backend's dependencies are target-gated, so a native build never pulls in
  wasm-bindgen and a browser build never pulls in a codec.

✅ Decided 2026-12-12 by the maintainer: build the crate in rust2 now, and
move it into [web-rs](https://github.com/kixelated/web-rs) as `web-codecs`
0.4 once it is stable, following the charter in
[the questline](/quest/README.md). Here, a crate change and the rust2-ts
gaps it exposes land in one PR, gated by the native report and the
TypeScript snapshot. Rejected: adding native backends to `web-codecs`
directly, where each rust2-ts fix needs a cross-repo pin bump and web-rs's CI
cannot run the translated build. Web APIs beyond WebCodecs become sibling
web-rs crates once they graduate.

**Shape.** Use short module-scoped names:
`video::{Chunk, Frame, Decoder, Decoded, DecoderConfig, Encoder, Encoded, EncoderConfig}`
and the same set under `audio::`, where `audio::Data` stands for `AudioData`.
Reuse web-codecs' proven split:
- `Config::build()` returns an input handle plus an output stream.
- Outputs come from poll-first `poll_next`, with an `async fn next` on top.
  Waits and queues use `kio` on both backends.
- `build` and `Frame::copy_to` are async on both backends, because the
  browser checks a config and copies a frame asynchronously.
- Dropping a handle closes it. There is no `close()`.
- `Clone` on a `Frame` or `Data` clones the browser object on the web
  (`VideoFrame.clone()`), so each clone closes independently, as a native copy
  does.

Values are plain Rust:
- A chunk's payload is `Bytes`.
- `ChunkType` is an enum.
- Durations are `Option<Duration>`, where `Duration` is the crate's own type.
- Codecs are a `#[non_exhaustive]` enum with typed parameters, such as H.264
  profile, constraints and level. The enum renders to the WebCodecs codec
  string and parses from it.

`Timestamp` (signed) and `Duration` (unsigned) are microsecond newtypes
limited to JS's safe integer range on every backend, because WebCodecs counts
whole microseconds. Out-of-range input fails once, at construction. Converting
from a `std::time::Duration` with a sub-microsecond remainder also fails there.
Both backends therefore accept exactly the same values. `Error` is an enum of the WebCodecs failure
kinds (`NotSupported`, `InvalidState`, `Data`, `Range`, `Quota`), and both
backends agree on valid supported streams, shared input validation and the
error kind for failures both detect. A decoder can conceal bitstream damage
another rejects. Test malformed framing on both without duplicating a decoder
in the browser to detect concealed damage. Codec support is a runtime
capability, as it already is across browsers. `Config::is_supported` answers
it, and `build` fails with `NotSupported`. A missing API item is a compile
error.

**Native backend.** ✅ Decided 2026-12-12 by the maintainer: every native
codec comes from [moq-dev/kodecs](https://github.com/moq-dev/kodecs), the
maintainer's own safe-Rust codecs, so they run on every native platform with
no system library and no per-platform refusal. Rejected: vendored `openh264`
and per-platform encoders.
- `kodecs-h264` decodes 8-bit 4:2:0 through High profile, and encodes
  Constrained Baseline.
- `kodecs-opus` encodes and decodes audio.

Each kodecs gap this plan needs is a cross-repo dependency with its own
kodecs issue, which the [encoder quest](/quest/m4/web-types/video-encode.md)
waits on or works around.

Native work runs inline on the calling thread and queues its outputs. Move it
to a worker thread only after measurement shows it is needed. File problems on
kodecs as issues there.

**Web backend.** The crate declares its own `#[wasm_bindgen]` imports for the
WebCodecs classes it calls. `web-sys` gates WebCodecs behind
`--cfg=web_sys_unstable_apis`, and that consumer flag is a configless gap. The
rejected option was depending on `web-sys`'s unstable bindings. rust2-ts lowers
any crate's imports to direct browser calls, with no `ts.toml`, no `[bind]`
and no special case for this crate. A `Frame` or `Data` holds its browser
object and closes it on drop. Conversions to and from `web-sys` types wait
until a caller holds `web-sys` objects, since they would bring back the
unstable cfg.

**Differential harness.** `rust2-web-harness` is a `publish = false` crate at
`web/harness/`. It runs scripted cases and prints one report:
- Merge gate: `cargo test` runs it natively and compares the report with
  `web/harness/expected/`.
- Nightly Chromium (the bench shell): `nightly/ts/fixtures/web` runs the same
  harness in the browser, both translated by rust2-ts and as a wasm-bindgen
  cdylib. Both builds must print the same expected report. The fixture has a
  roots-only `ts.toml`, as the encoder fixture does, until
  [ts-configless](/quest/m4/ts-configless.md) removes `--config`.
- Checks that need the native decoder or `opus_compare` run host-side. The
  browser runner posts each build's payloads to the test process.
- Merge gate: a snapshot of the translated TypeScript is checked, as
  `encoder_snapshot` already is.

Every report line is a fact both backends must share. Two kinds of facts can
differ between backends, and each is reported separately:
- Which configs a backend supports.
- Encoder output bytes, which only the two browser builds must match.

Fix any native/translated/wasm-bindgen difference in the layer that causes it.
Do not paper over it in the report.

## Related

- [Configless rust2-ts](/quest/m4/ts-configless.md) - retires the harness fixture's roots-only `ts.toml`
- [Model translation](/quest/m4/ts-model/README.md) - same safe-Rust boundary for generic web types
- [Rust-native zlib crate](/quest/m4/zlib/README.md) - same native-plus-browser pattern for DEFLATE/zlib compression
