# [S] Measure state matching strategies in kla on moq's models

## Goal

A measurement report compares 64-bit fingerprints, 128-bit fingerprints, and exact `Eq` state matching in `kla::check` and `kla::live` on `moq`'s real models (states/sec, peak bytes/state, and verdicts) so the maintainer can choose `kla`'s collision-safety design from evidence.

Non-goal: changing `kla`'s public API or default in the measurement PR.

## Plan

`kla::Machine` requires `Clone + Eq + Hash`, yet `kla::check` (`kla/src/lib.rs:247`) and `kla::live` (`kla/src/liveness.rs:247`) never call `Eq`: both deduplicate strictly by 64-bit `DefaultHasher` fingerprint. At 93.8M states the birthday collision probability is ~1 in 4,200 (and in `kla::live`, a collision silently rewires `Graph::index` edges to the wrong node), and a valid custom `Hash` impl that omits an `Eq`-distinguished field causes deterministic silent collisions.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Measure **64-bit fingerprint vs 128-bit fingerprint vs exact `Eq`** side by side across both `check` and `live` (rejected: measuring only 64-bit vs exact `Eq`), since storing 93.8M full heap-allocated states may blow RAM whereas 128-bit fingerprints drop birthday collision risk to ~1e-23 for +8 bytes/state with zero heap retention.

Guidance:

- Prototype 128-bit fingerprinting (e.g. keyed SipHash/xxh3/two independent 64-bit hashes) and exact `Eq` storage (open-addressed or bucketed table keyed by hash) beside today's 64-bit `Visited` and `Graph::index`.
- Measure throughput (states/sec), peak RSS / bytes per state, and exact state/edge counts on representative `moq` safety and liveness models across small, medium, and large state spaces.

Decided 2026-12-02 ([maintainer decision](https://github.com/kixel-ai/rust2/pull/1234#issuecomment-7353716093)):

- ✅ Default to **128-bit fingerprints with opt-in exact `Eq` matching** for both checkers.
  The [measurement report](../../kla/bench/state-matching/README.md#decision) shows the memory
  cost and reduction in accidental collision risk. The maintainer rejected exact matching by
  default because of the measured throughput and memory cost, and rejected keeping the 64-bit
  default because of its higher collision risk.
  [Production follow-up](https://github.com/kixel-ai/rust2/issues/1249)

## Closes

- [#1190](https://github.com/kixel-ai/rust2/issues/1190)
