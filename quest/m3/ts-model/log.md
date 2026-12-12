# [L] Translate kio's log through its safe API

## Goal

Stock `kio::log` works for the model's group entries in single-threaded TypeScript.
Native Rust keeps the same lock-free implementation, proofs and `Send + Sync` bounds.

## Plan

**Agent proposal for the [model epic](/quest/m3/ts-model/README.md).** Map
`Writer<T>`, `Reader<T>` and `Read<'_, T>` as handles on shared segmented storage.
Keep full-width base and end indices, reservation, slot growth and the source's
wasm32 layout charges (`HEAP`, `SEGMENT_HEAP`, spilled list capacity and `heap()`).
The model uses these charges for admission and eviction.

Advance the visible base immediately on eviction. A fresh lookup below it returns
`Err(Evicted)` to a reader and `None` to the writer. Keep retired entries alive
across a held read, including partial-segment eviction. Model the epoch collector's
pins and deferred drops explicitly, including across logs sharing the collector.
An idle reader pins nothing. Dropping the writer evicts to the end.

Differentially replay reserve, push, cloned reads, skip past end, refill, overflow
and writer drop against stock Rust. Include `a_read_outlasts_eviction`'s held
reference and re-read under the same guard. Check heap deltas against Rust built
for wasm32, and drop traces through reclamation, including exactly-once destruction
of entries in a still-live segment.
