# [L] Consume VM byte buffers without copying the unread suffix

## Goal

Repeated small `advance`, `split_to` and `copy_to_bytes` operations scale with consumed bytes and preserve native `bytes` behavior and the VM’s checked memory model.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Measure an advancing range or deque against the codec workload. Choose the simplest representation that removes quadratic copying and preserves independent ownership.

[The VM buffer implementation](https://github.com/kixel-ai/rust2/pull/1866) calls `Vec::split_off` on arena addresses in `vm/buffer.rs`. Count moved addresses and measure instructions and CPU for a fixed payload consumed in shrinking chunks, including one-byte reads of 64 KiB. Compare a movable start with a deque on the codec path. Charge retained storage, compaction, indexing and drop costs as well as splits.

Keep each live slot owned exactly once across disjoint views and mutation. Preserve slot epochs, stale-view refusal, bounds, panic behavior and release order through empty, exact, out-of-bounds and interleaved operations. Differentially run seeded sequences with native `Bytes` and `BytesMut`, exercise view invalidation independently, and verify the measured scaling over increasing payloads.

## Closes

- [#1891](https://github.com/kixel-ai/rust2/issues/1891)
