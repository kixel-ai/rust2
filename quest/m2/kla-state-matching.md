# [S] Measure state matching strategies in kla on moq's models

## Goal

A measurement report compares 64-bit fingerprints, 128-bit fingerprints, and exact `Eq` state matching in `kla::check` and `kla::live` on `moq`'s real models (states/sec, peak bytes/state, and verdicts) so the maintainer can choose `kla`'s collision-safety design from evidence.

Non-goal: changing `kla`'s public API or default before the measurements report.

## Plan

`kla::Machine` requires `Clone + Eq + Hash`, yet `kla::check` (`kla/src/lib.rs:247`) and `kla::live` (`kla/src/liveness.rs:247`) never call `Eq`: both deduplicate strictly by 64-bit `DefaultHasher` fingerprint. At 93.8M states the birthday collision probability is ~1 in 4,200 (and in `kla::live`, a collision silently rewires `Graph::index` edges to the wrong node), and a valid custom `Hash` impl that omits an `Eq`-distinguished field causes deterministic silent collisions.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Measure **64-bit fingerprint vs 128-bit fingerprint vs exact `Eq`** side by side across both `check` and `live` (rejected: measuring only 64-bit vs exact `Eq`), since storing 93.8M full heap-allocated states may blow RAM whereas 128-bit fingerprints drop birthday collision risk to ~1e-23 for +8 bytes/state with zero heap retention.

Guidance:

- Prototype 128-bit fingerprinting (e.g. keyed SipHash/xxh3/two independent 64-bit hashes) and exact `Eq` storage (open-addressed or bucketed table keyed by hash) beside today's 64-bit `Visited` and `Graph::index`.
- Measure throughput (states/sec), peak RSS / bytes per state, and exact state/edge counts on representative `moq` safety and liveness models across small, medium, and large state spaces.
- Summarize the trade-off (including whether exact `Eq` should be default, opt-in, or replaced by 128-bit fingerprints by default with exact opt-in for custom `Hash` checking) and record the maintainer's pick.

## Waiting

- Maintainer: choose the collision-safety design. The [measurement report](../../kla/bench/state-matching/README.md)
  recommends a 128-bit default with opt-in exact matching. The alternatives are exact matching by
  default for a deterministic guarantee, or the current 64-bit default with opt-in exact matching
  to minimize the default's memory use. Record the pick before closing this quest.

## Closes

- [#1190](https://github.com/kixel-ai/rust2/issues/1190)
