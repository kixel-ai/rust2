# [M] H.264 video encoder in rust2-web

## Goal

`video::EncoderConfig`, `Encoder` and `Encoded` encode H.264 natively and, in
the browser, through WebCodecs' `VideoEncoder`. Every backend gives the same chunk metadata and
decodable output.

## Plan

- `EncoderConfig` holds the codec, the size, the bitrate and the frame rate.
- `encode` takes a `Frame` and an explicit key-frame request.
- Each output is a `Chunk` plus the decoder config, avcC included, the first
  time it changes.
- On the web, `is_supported` awaits `VideoEncoder.isConfigSupported`.

Encoders legitimately produce different bytes, so the report splits two ways:
- Shared lines must match on all three backends:
  - Output count and timestamps.
  - Durations.
  - Key frames exactly where requested.
  - Decoder config presence.
  - Decoding each side's output with the native decoder gives the right
    dimensions and frame count.
- Payload hashes must match only between the translated and wasm-bindgen
  builds, as the encoder fixture already checks.

Also report the errors for a frame of the wrong size and for encoding after a
failure.

## Waiting

- Maintainer: Which native H.264 encoder should back `video::Encoder`? kodecs
  decided on 2026-12-10 to delete `kodecs-h264`'s software encoder
  ([quest](https://github.com/moq-dev/kodecs/blob/main/quest/m1/drop-h264-encoder.md)),
  and the 0.4 encoder ignores the bitrate and later key-frame requests.
  - `openh264`, vendored and statically linked (Recommended) - this is
    moq-video's fallback today. It builds on every native platform with a
    C++ compiler, plus nasm on x86 unless its assembly is turned off. Its
    `unsafe` stays inside a native-only dependency that rust2-ts never
    translates. A source build falls outside Cisco's patent license, which
    covers only Cisco's own binaries.
  - Per-platform hardware encoders (VideoToolbox, Media Foundation, VA-API,
    MediaCodec) - faster, but a backend per platform plus refusals where none
    exists.
  - Defer native encoding - `Encoder` would exist only in the browser, and a
    native build would refuse it at compile time.

## Required

- [Video decoder](/quest/m3/web-types/video-decode.md) - the native decoder that checks encoded output
