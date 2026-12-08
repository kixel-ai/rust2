# [L] Translate moq-net's model to TypeScript

## Goal

[rust2-ts](/ts/README.md) translates `moq-net`'s model layer, with the workspace crates it
calls (`kio`, with its clock), as it translates the codec today, with a differential harness
and `frames.ts` workload, without regressing native Rust hot-path performance in `kio::log`
or `moq_net::model::frame::Segment`.

## Plan

Decided with the maintainer on 2026-12-07 (`/quest-plan` in `rust2`), after `moq-dev/moq`
deleted `quest/m3/rs2ts-model-subset.md` so native Rust hot paths do not regress for
`rust2-ts`:

- ✅ **Single-threaded `wasm32` safe backend in `kio` and `moq-net`:** unblock `ts-model`
  via standard `#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]`
  implementations in `kio::log` (safe `RefCell<VecDeque<Option<T>>>`, dropping
  `crossbeam-epoch` on single-threaded `wasm32`) and `moq_net::model::frame::Segment` (safe
  `BytesMut`/frozen-slice buffer on single-threaded `wasm32`), tracked in
  [moq-dev/moq#11103](https://github.com/moq-dev/moq/issues/11103). Native builds keep the
  Verus-proved lock-free `kio::log` and raw-pointer `Segment` untouched, `rust2-wasm` also
  drops `crossbeam-epoch` on single-threaded `wasm32`, `moq`'s existing `wasm32` CI exercises
  the safe backend, and no `rust2`-specific `#[cfg(rust2_ts)]` flag or `moq`-specific
  lowering in `rust2-ts` is added (rejected: deleting `ts-model`; parking without a concrete
  path; Cargo feature flag; mapping `kio::log` and `Segment` inside `rust2-ts`; deferring
  the strategy behind `dom-boundary-bench`).

Prior settled context (carried from the epic before splitting `translate.md` and
`routes.md`):

- [moq-dev/moq#10624](https://github.com/moq-dev/moq/pull/10624) already landed the other
  model cleanups: explicit ids in place of address keys (`model/cache.rs`,
  `model/frame.rs`), `ptr::eq` for `FrameContent`, safe `[Option<Frame>; 8]` frame batch,
  and std-backed `Ordered` and `Slots` in place of `hashlink` and `slab`.
- Addresses stay refused (`as usize`, `addr`, `expose_provenance`, raw-pointer `Hash`/`Ord`)
  with pointer identity (`ptr::eq`, `Arc::ptr_eq`, `Weak::ptr_eq`) translating as JS
  identity (decided 2026-11-07, [#596](https://github.com/kixel-ai/rust2/pull/596)).
- `moq_net::Path` already translates in `rust2-ts` (`str::from_utf8_unchecked` and
  `arrayvec::ArrayString` are lowered).
- Bump the model fixture's `moq` pin (`ts/fixtures/model/Cargo.toml`) past
  [moq-dev/moq#11103](https://github.com/moq-dev/moq/issues/11103), confirm `just ts census`
  on `ts/moq/model.toml` reaches zero refusals, extend the differential harness in
  `ts/fixtures/model` from `Timestamp` to the full model roots, and add the `frames.ts`
  async model workload. `ts/moq/model.toml`'s remaining binds (`flate`, `clock`, `Tasks`)
  stay for [ts-configless](/quest/m3/ts-configless.md).
- The shared npm runtime (`rs.ts`) is published only once two generated packages need it.

Public API: the translator's output for `moq-net`'s model.

## Waiting

- moq-dev/moq: [moq-dev/moq#11103](https://github.com/moq-dev/moq/issues/11103) lands:
  single-threaded `#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]`
  safe backends for `kio::log` and `moq_net::model::frame::Segment`. Verify by bumping the
  pin and running `just ts census` on `ts/moq/model.toml`.
