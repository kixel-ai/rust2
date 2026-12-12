# [M] Opus audio encoder and decoder in rust2-web

## Goal

`audio::{Chunk, Data, Decoder, Decoded, DecoderConfig, Encoder, Encoded, EncoderConfig}`
handle Opus. Natively they use `kodecs-opus`. In the browser they use
WebCodecs' `AudioDecoder`/`AudioEncoder`, both translated by rust2-ts and
through wasm-bindgen. Every backend gives the same metadata and conformant
audio.

## Plan

- `Data` owns interleaved or planar `f32` and `i16` samples natively, with
  `copy_to` per plane. On the web, it holds an `AudioData` and closes it on
  drop.
- `Chunk`, the configs and the errors follow the
  [video types](/quest/m3/web-types/types.md).

Neither kodecs-opus nor browser libopus builds promise bit-exact output, so
the report splits:
- Shared lines must match on all three backends: packet count, timestamps,
  durations, sample counts and channel layout.
- The decode check passes RFC 8251's `opus_compare` conformance test against
  the native decode of the same packets. That test is the codec's own
  acceptance criterion.
- Encoded payload hashes must match only between the translated and
  wasm-bindgen builds.

## Required

- [Crate and types](/quest/m3/web-types/types.md) - shared `Timestamp`, `Error` and the harness
