# [M] rust2-web crate with video chunk and frame types

## Goal

The `rust2-web` crate exists with `Timestamp`, `Duration`, `Error`, `video::Chunk` and
`video::Frame` on its native and web backends. The
[differential harness](/quest/m3/web-types/README.md) gives the same report in
three builds: native, rust2-ts's translation in Chromium, and wasm-bindgen in
Chromium.

## Plan

- `Chunk` is a plain Rust value with a `ChunkType`, a `Timestamp`, an
  `Option<Duration>` and a `Bytes` payload. Its backends share it unchanged.
- A native `Frame` owns its planes in I420, NV12, RGBA and BGRA, with
  `coded_size`, `visible_rect`, `timestamp`, `duration`, `allocation_size` and
  `copy_to`. `copy_to` writes into a `&mut [u8]` and returns each plane's
  layout.
- On the web, `Frame` holds a `VideoFrame` and closes it on drop. It is built
  from planes through `VideoFrame`'s buffer constructor.

Report these cases:
- Key and delta chunks.
- Negative timestamps, timestamps at the safe-integer bounds, and timestamps
  just past them, which fail with `Range`.
- Duration set and unset, at the safe-integer bound and past it, and
  converted from a `std::time::Duration` with a sub-microsecond remainder,
  which fails with `Range`.
- Frame `copy_to` into an exact buffer, into a `&mut buf[off..]` subslice, and
  into a short buffer, which fails with `Range`.
- Plane layouts for each format, and odd dimensions.

Scaffold the harness crate, `nightly/ts/fixtures/web`, the nightly Chromium test
and the merge-gate snapshot. Record the Chromium run under the PR's
`## Validation`, because `just ci` runs only the snapshot.
