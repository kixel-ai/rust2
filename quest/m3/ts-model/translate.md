# [L] Translate moq-net's model to TypeScript

## Goal

[rust2-ts](/ts/README.md) translates `moq-net`'s model layer, with the workspace crates it
calls (`kio`, with its clock), as it translates the codec today, with a differential harness
and `frames.ts` workload, without regressing native Rust hot-path performance in `kio::log`
or `moq_net::model::frame::Segment`.

## Plan

**Agent proposal for the [December 11 replan](/quest/m3/ts-model/README.md).**

- Advance the [model fixture](/ts/fixtures/model/Cargo.toml) and lockfile to a
  stock moq revision with [explicit IDs](https://github.com/moq-dev/moq/pull/10624)
  and the subsequent safe batch, slot and collection changes. The current pin
  still casts addresses to keys. Keep the codec canary green, inline `Path`,
  wide `u128`, `SmallVec` as `rs.Vec` and supported pointer identity as JS identity.
- Make a rust2 fixture facade re-export the full `ts/moq/model.toml` root set.
  Cover both endpoints of origin, broadcast, track, group, frame and bandwidth,
  plus `cache::Pool`, `broadcast::Tracks` and `Timestamp`. Preserve
  all methods and impls the roots select. Reuse the facade if
  [ts-configless](/quest/m3/ts-configless.md) already retired the TOML invocation
  and its census-only `[bind]` entries. Keep default features off.
  Expose async reads via `kio::wait` over `poll_read_frame`
  and `poll_recv_group` so the workload needn't pull in Tokio or sessions.
- Seed the model census with translation's discovered public exports, including
  dependency re-exports. Reserve the empty-root `every_item()` walk for whole-crate
  diagnostics. It scans local definitions and misses re-exported methods. Prove
  coverage with a refusal reachable only through a re-exported dependency method,
  checking the same Rust span in both modes.
- Give private `frame::Segment` one fixed-capacity byte buffer. Map construction,
  suffix writes, destruction and `Filled::as_ref` together. Keep `capacity` readable
  and lend only the published prefix through `Bytes::from_owner`. Retain old slices
  when a growing segment is replaced. Translate publication, overlap validation,
  charging and chain sealing from source. No general raw-pointer lowering.
- Translate the model clock, `util::{Tasks, TasksWeak, TaskSet}` and `kio::Tasks`
  from source. Map host reads of monotonic and wall time to Web APIs, preserving
  kio's origin, captured clock and jitter. Support the reached boxed callbacks,
  polling, wakeups, weak handles and cancellation on drop in the translator.
  Close remaining safe-Rust gaps at the offending constructs with differential
  cases. Keep unsupported uses as compile errors with spans.

Require zero reported refusals in the model census (`--census` exits successfully
even with refusals), actual full translation and strict `tsc` in rust2 CI. Check
that a changed private layout fails at its span. Extend the timestamp and prefix
harness to compare all roots against unmodified Rust on identical scripted time,
randomness and poll schedules. For host clock reads use a wasm32-wasip1 Rust
reference with scripted imports, since wasm32-unknown-unknown lacks a clock.
Exercise compressed and plain frames, chunking,
retained slices across growth, conflicting overlap, eviction, expiry, errors,
wake and drop order. Run the async `frames.ts` producer/consumer workload through
the generated API, including pending reads and cancellation.

The shared `rs.ts` npm runtime still waits for two generated packages.

## Required

- [Log](/quest/m3/ts-model/log.md) - storage and eviction for group entries
- [DEFLATE](/quest/m3/ts-model/deflate.md) - compressed tracks without bindings
- [Config-optional CLI](/quest/m2/ts-release/cli-ergonomics.md) - discover the facade's public re-exports without a config
