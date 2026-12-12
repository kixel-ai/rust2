# [M] Translate the streaming DEFLATE calls used by compressed tracks

## Goal

The model's `flate` module translates from stock Rust, including synchronous raw
DEFLATE across frames, with identical compressed bytes, decoded payloads and
failures. Rust2 supplies the codec without a consumer binding.

## Plan

**Agent proposal.** Map the reached `flate2::Compress` and `Decompress` operations
at their safe API. At rust2 packaging time, generate a JS runtime module from a
small facade over the pinned `flate2`/`zlib-rs` build using the checked wasm32
and Binaryen `wasm2js` path in [the bench](/ts/bench/build.ts). Keep the facade's
byte buffers and handles internal, preserve full-width counters, and ship the
generated JS with its typed adapter only to translations that reach it. Consumers
need neither Binaryen nor a WASM loader. Refuse unverified backend/version/feature
combinations at the call span.

Keep framing, sync-flush marker handling and output bounds in the translated model.
Differentially test against Rust with the same backend and features. Compare each
call's consumed and produced bytes, status, errors and totals across chunk splits,
full output buffers, empty input, dictionary reuse, reset, malformed and truncated
streams. Compare compressed bytes directly, since a round trip can hide drift.

## Waiting

- Maintainer: Compressed tracks require synchronous per-frame sync flush and exact zlib-rs output. How should rust2 supply that codec in plain JS?
  - Generate JS from the pinned codec with wasm2js (Recommended) - Reuse the Rust algorithm and existing bench toolchain. Include the generated module and buffer copies in measurements.
  - Port the codec to TypeScript - Avoid the generated linear memory and build step, but maintain byte-level agreement with zlib-rs on every update.
