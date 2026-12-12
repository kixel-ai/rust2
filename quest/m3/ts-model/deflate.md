# [M] Call zlib-rs WASM from translated compressed tracks

## Goal

Translated TypeScript calls the same synchronous raw DEFLATE backend as moq.
Compressed bytes, decoded payloads and errors match Rust across frames.

## Plan

✅ [December 11 decision](https://github.com/kixel-ai/rust2/pull/1625#issuecomment-7645486077).
Compile a small Rust facade over the pinned `flate2` and `zlib-rs` to
WASM with moq's backend features. Reject a handwritten TypeScript port and `wasm2js` conversion. The browser's
`CompressionStream` cannot sync-flush each frame. Exclude `miniz_oxide` while
[its sync flush can truncate output](https://github.com/Frommi/miniz_oxide/issues/210).

Expose only the reached safe `Compress` and `Decompress` operations through
`rust2-wasm`. Package the module and typed adapter only for translations that
reach them. Initialize WASM before model calls, fail setup if loading fails,
and keep each subsequent call synchronous. Maintain one stream per Rust owner,
copy only the input and produced output across the boundary, preserve full-width
totals, reset on the Rust reset and release on drop. Reject unsupported backend,
feature or API combinations at the Rust call span. Document this explicit
dependency in [the translator guide](/nightly/ts/README.md) when it ships.

Leave [moq's framing](https://github.com/moq-dev/moq/blob/a2091991cea45431abed0babce86ae81fe0d4070/rs/moq-net/src/model/flate.rs),
marker removal and restoration, size bounds and error handling in the translated
Rust. Compare each call against Rust with the same backend, including consumed
and produced bytes, totals, status and errors. Cover chunk splits, full buffers,
empty frames, shared history, independent groups, reset, malformed and truncated
input. Include the upstream 31,751-byte case with 8 KiB buffers and compare
compressed bytes directly. A round trip alone can hide drift.
