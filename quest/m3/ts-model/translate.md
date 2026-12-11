# [L] Translate moq-net's model to TypeScript

## Goal

[rust2-ts](/ts/README.md) translates `moq-net`'s model layer, with the workspace crates it
calls (`kio`, with its clock), as it translates the codec today, with a differential harness
and `frames.ts` workload, without regressing native Rust hot-path performance in `kio::log`
or `moq_net::model::frame::Segment`.

## Plan

Follows the 2026-12-07 decision in [the model epic](/quest/m3/ts-model/README.md): unblock
model translation via standard single-threaded
`#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]` safe backends for
`kio::log` and `moq_net::model::frame::Segment`
([moq-dev/moq#11103](https://github.com/moq-dev/moq/issues/11103)).

- The single-threaded `wasm32` `kio::log` backend must preserve `Writer<T>: Send + Sync`,
  `Reader<T>: Send + Sync`, `Evicted` semantics, heap-byte accounting, immediate drop of
  evicted entries, and `kio::log`'s held-read-across-eviction contract (a reader holding
  `&T` from `Read::get(&mut self)` while a writer evicts on the same thread must not panic
  or dangle, e.g., `Arc<Mutex<VecDeque<Arc<T>>>>` where `Read` stores the cloned `Arc<T>`
  and unlocks before returning `&T`, passing the existing held-read eviction tests).

Prior settled context (carried from the epic before splitting `translate.md` and
`routes.md`):

- `u128` stays on the [wide-integer](/ts/README.md#design) representation (decided
  2026-10-23).
- `smallvec::SmallVec` maps into the runtime as `rs.Vec` under rule 2 of
  [m3's unsafe policy](/quest/m3/README.md) (decided 2026-11-07; rejected: `moq` dropping
  `smallvec`).
- Addresses stay refused (`as usize`, `addr`, `expose_provenance`, raw-pointer `Hash`/`Ord`)
  with pointer identity (`ptr::eq`, `Arc::ptr_eq`, `Weak::ptr_eq`) translating as JS
  identity (decided 2026-11-07, [#596](https://github.com/kixel-ai/rust2/pull/596)).
- [moq-dev/moq#10624](https://github.com/moq-dev/moq/pull/10624) and subsequent model
  refactors already cleared the other `moq-net` model refusals: explicit ids in place of
  address keys (`model/cache.rs`, `model/frame.rs`, `model/track/admits.rs`), `ptr::eq` for
  `FrameContent`, safe `[Option<Frame>; 8]` frame batch, safe `model/track.rs` `Slot`, and
  std-backed `Ordered` and `Slots` in place of `hashlink` and `slab` (verified at `moq`
  `main`: zero `unsafe` and zero pointer-address reads remain in `rs/moq-net/src/model/`
  outside `frame.rs::Segment`).
- `moq_net::Path` already translates in `rust2-ts`: its inline `Repr` uses `[u8; INLINE]`,
  `slice::copy_from_slice`, and `str::from_utf8_unchecked`, and `Path::concat` uses
  `arrayvec::ArrayString`, all lowered by `ts/src/lower/`.
- Bump the model fixture's `moq` pin (`ts/fixtures/model/Cargo.toml`) past
  [moq-dev/moq#11103](https://github.com/moq-dev/moq/issues/11103), confirm `just ts census`
  on `ts/moq/model.toml` reaches zero refusals, wire in `moq`'s type-checked binding files
  for `ts/moq/model.toml`'s `[bind]` entries (`flate`, `clock`, `kio::clock::wall`, `Tasks`)
  so the runnable translation type-checks cleanly (retiring `[bind]` itself stays in
  [ts-configless](/quest/m3/ts-configless.md)), extend the differential harness in
  `ts/fixtures/model` from `Timestamp` to the full model roots, and add the `frames.ts`
  async model workload.
- The shared npm runtime (`rs.ts`) is published only once two generated packages need it.

Public API: the translator's output for `moq-net`'s model.

## Waiting

- kixel-ai/rust2: single-threaded `#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]`
  safe backends for `kio::log` and `moq_net::model::frame::Segment` (preserving `Send + Sync`
  and held-read eviction tests) and the type-checked binding files named by `ts/moq/model.toml`
  (`flate`, `clock`, `Tasks`) exist somewhere this quest can use them. moq closed
  [moq-dev/moq#11103](https://github.com/moq-dev/moq/issues/11103) as not planned on 2026-12-08
  (moq has no wasm32 CI), and [moq-dev/moq#11091](https://github.com/moq-dev/moq/pull/11091)
  keeps `rust2-ts` and `#[cfg]`-split work in rust2 until [rust2-wasm](/quest/m2/wasm/README.md)'s report justifies
  it, so check that report, or plan rust2 supplying the backends itself. Verify by running
  `just ts census` on `ts/moq/model.toml` (zero refusals) and a full `rust2-ts` translation +
  `tsc` check with those binding files.
