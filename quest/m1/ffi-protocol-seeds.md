# [S] Rotate nightly FFI ownership protocol seeds and support single-seed replay

## Goal

Nightly `api_protocol_nightly` and `api_go_protocol_nightly` runs exercise fresh, disjoint ownership-protocol seed batches on every scheduled run at zero extra CI cost, and any failing seed can be replayed on its own via an environment variable.

Non-goal: rotating the fixed seeds used by merge-queue protocol tests, which must remain fixed so `Step` content-replay caching stays warm.

## Plan

`ffi/tests/fixtures.rs` currently runs `api_protocol_nightly` with fixed seeds `500..20_500` and `api_go_protocol_nightly` with fixed seeds `100..5100`. Nightly sets `RUST2_FRESH=1` and spends ~11 minutes every run re-executing the exact same 8M+ operations, and `ffi/tests/fixtures/protocol.rs` offers no way to rerun a single failing seed without running the full batch.

Guidance:

- Rotate nightly starting seeds by UTC 6-hour slot (compatible with [nightly-batch](/quest/m0/nightly-batch.md)'s 6-hourly cadence), **striding by at least `count`** (or mixing `(slot, index)` via splitmix/hash) so consecutive runs are disjoint. Do not start at raw `YYYYMMDD`, which would overlap consecutive runs by 19,999 of 20,000 seeds.
- Print the active seed range and exact single-seed replay command (`RUST2_PROTOCOL_SEED=<seed>`) when a run starts or fails, mirroring `ffi/tests/fixtures/shapes.rs`'s `RUST2_SHAPES_SEED` pattern.
- Keep merge-queue tests (`api_protocol`, `api_go_protocol`, etc.) on fixed seeds so `Step` replay remains 100% warm.

## Closes

- [#1193](https://github.com/kixel-ai/rust2/issues/1193)
