# Translate moq-net's model to TypeScript

## Goal

[rust2-ts](/nightly/ts/README.md) translates `moq-net`'s model layer (with `kio`) and compares its
generated `pub` API against `rust2-wasm` on `bench/ffi`'s model cases without degrading
native Rust hot-path performance in `kio::log` or `moq_net::model::frame::Segment`.

## Plan

Decided with the maintainer on 2026-11-09, in the quest audit: ✅ WASM ships, and the
translation must beat it. [rust2-wasm](/quest/m2/wasm/README.md) is `moq`'s browser route,
and its gate compares this translation against it; `moq` adopts the translation only where
the measurements show it faster or smaller. This supersedes the 2026-11-01 decision that
the translated model alone was `moq`'s browser route (rejected: JS-only staying the goal;
pausing the translator).

Decided with the maintainer on 2026-11-12, in the quest audit: ✅ move this epic to `m3`
with a `Required` on [the WASM gate](/quest/m2/wasm/README.md) (deferred then while `#722`
held its branch; applied on 2026-12-07). Also split the model fixture's `moq` pin from the
exporter's ([kixel-ai/rust2#794](https://github.com/kixel-ai/rust2/pull/794)).

Decided with the maintainer on 2026-12-07 (`/quest-plan` in `rust2`), after `moq-dev/moq`
deleted `quest/m3/rs2ts-model-subset.md` and `quest/m3/safe-path.md` to protect native Rust
hot paths:

- ✅ **Keep `ts-model` alive in `m3` behind the WASM gate via a single-threaded `wasm32`
  safe backend in `kio` and `moq-net`:** ship `moq-net` to browsers via `rust2-wasm` first,
  keep `ts-model` waiting on [the WASM gate](/quest/m2/wasm/README.md) (and therefore on
  [dom-boundary-bench](/quest/m2/wasm/dom-boundary-bench.md)), and settle the model's
  translation path now through standard
  `#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]` safe backends for
  `kio::log` and `moq_net::model::frame::Segment`
  ([moq-dev/moq#11103](https://github.com/moq-dev/moq/issues/11103)). Native builds keep the
  Verus-proved lock-free `kio::log` and raw-pointer `Segment` untouched, `rust2-wasm` drops
  `crossbeam-epoch` on single-threaded `wasm32`, `moq`'s `wasm32` CI exercises the safe
  backend, and no `rust2`-specific `#[cfg(rust2_ts)]` flag or `moq`-specific lowering in
  `rust2-ts` is added. This supersedes the 2026-11-07 no-twins decision for single-threaded
  `wasm32` targets (a narrow target-boundary exception to `AGENTS.md`'s stock-crate rule,
  since single-threaded `wasm32` genuinely lacks threads and benefits `rust2-wasm` too) and
  supersedes the 2026-11-09 rejection of freezing model work behind the gate (rejected:
  deleting `ts-model`; parking without a path; Cargo feature flag; mapping `kio::log` and
  `Segment` inside `rust2-ts`; leaving the backend strategy undecided until after
  `dom-boundary-bench`).
- ✅ **Move `routes.md` here from `m2/wasm/`:** unblocks
  [the WASM gate](/quest/m2/wasm/README.md) (and `moq-dev/moq`'s `@moq/net` WASM adoption)
  so the gate evaluates on [dom-boundary-bench](/quest/m2/wasm/dom-boundary-bench.md)
  and the existing codec routes without waiting on `ts-model`, while keeping the `bench/ffi`
  model comparison sequenced right after [translate.md](/quest/m3/ts-model/translate.md).
  This supersedes the 2026-11-12 part that made `routes.md` a prerequisite of the gate
  (rejected: deleting `routes.md`; keeping `routes.md` inside `m2/wasm/`).

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ keep `ts-model` in `m3` waiting only on `moq-dev/moq#11103` (dropping the retired kill-switch `Required` on [m2/wasm](/quest/m2/wasm/README.md)). moq closed that issue as not planned on 2026-12-08, so [translate.md](/quest/m3/ts-model/translate.md) now waits on a replan of these backend decisions.

## Related

- [rust2-wasm](/quest/m2/wasm/README.md) - compares DOM/Web-API pipelines and crate-split trade-offs against `rust2-ts`
