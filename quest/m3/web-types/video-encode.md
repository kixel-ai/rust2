# [M] H.264 video encoder in rust2-web

## Goal

`video::EncoderConfig`, `Encoder` and `Encoded` encode H.264 natively with
`kodecs-h264` and, in the browser, through WebCodecs' `VideoEncoder`. Every backend gives the same chunk metadata and
decodable output.

## Plan

✅ Decided 2026-12-12 by the maintainer: the native encoder is
`kodecs-h264`'s Constrained Baseline encoder. Rejected: vendored `openh264`
(C++ toolchain, outside Cisco's patent license), per-platform hardware
encoders, and browser-only encoding. kodecs' 2026-12-10 plan to delete that
encoder predates this decision, so
[moq-dev/kodecs#239](https://github.com/moq-dev/kodecs/issues/239) asks kodecs
to keep it.

- `EncoderConfig` holds the codec, the size, the frame rate and an optional bitrate.
- `encode` takes a `Frame` and an explicit key-frame request.
- Each output is a `Chunk` plus the decoder config, avcC included, the first
  time it changes.
- On the web, `is_supported` awaits `VideoEncoder.isConfigSupported`.
  Natively, it reports Constrained Baseline H.264 only. Until kodecs-h264 has
  rate control ([moq-dev/kodecs#241](https://github.com/moq-dev/kodecs/issues/241)),
  a config with a bitrate is `NotSupported` natively, rather than silently
  ignored, and the harness reports it as a config-support difference.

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

- moq-dev/kodecs: keep `kodecs-h264`'s encoder rather than deleting it
  ([moq-dev/kodecs#239](https://github.com/moq-dev/kodecs/issues/239)); clear
  once kodecs main no longer plans `quest/m1/drop-h264-encoder.md`.
- moq-dev/kodecs: P frames with explicit key-frame requests
  ([moq-dev/kodecs#240](https://github.com/moq-dev/kodecs/issues/240)), since an
  I-frame-only encoder marks every chunk a key frame; clear once a released
  `kodecs-h264` encodes P frames.

## Required

- [Video decoder](/quest/m3/web-types/video-decode.md) - the native decoder that checks encoded output
