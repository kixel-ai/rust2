# [M] H.264 video encoder in rust2-web

## Goal

`video::EncoderConfig`, `Encoder` and `Encoded` encode H.264. Natively they
use `kodecs-h264`'s Constrained Baseline encoder. In the browser they use
WebCodecs' `VideoEncoder`. Every backend gives the same chunk metadata and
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

## Required

- [Video decoder](/quest/m3/web-types/video-decode.md) - the native decoder that checks encoded output
