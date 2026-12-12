# [M] H.264 video decoder in rust2-web

## Goal

`video::DecoderConfig`, `Decoder` and `Decoded` decode H.264 with the same
frames and errors on every backend. Natively they use `kodecs-h264`. In the
browser they use WebCodecs' `VideoDecoder`, both translated by rust2-ts and
through wasm-bindgen.

## Plan

- The codec enum starts with H.264 only. Its `avc1.PPCCLL` string round-trips.
- `DecoderConfig` takes an optional `description`, which is the avcC record.
  Without one, the stream is Annex B.
- On the web, `is_supported` awaits `VideoDecoder.isConfigSupported`.
  Natively, it reports what kodecs-h264 decodes.
- `decode` takes a `Chunk`. `flush` awaits every queued output.
- Feeding a delta chunk first fails with `Data`, as WebCodecs requires.
  Natively, a kodecs decode error also fails with `Data`.

Decode clips from kodecs-h264's `tests/data`:
- Baseline, Main with B-frames, and High 8-bit 4:2:0.
- Each in Annex B and in avcC form.

H.264 decoding is bit-exact, so the report hashes each frame's planes:
- Normalize NV12 to I420 losslessly first, since browsers may output either.
- Also report timestamps, output order, the frame count after `flush`, and the
  error for a corrupted chunk.

High 10, 4:2:2 and 4:4:4 clips need `Frame` formats the crate does not have
yet. Both backends report them unsupported.

## Required

- [Crate and types](/quest/m3/web-types/types.md) - `Chunk`, `Frame` and the harness
