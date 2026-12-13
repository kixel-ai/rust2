# [L] Translate moq-net's model to TypeScript

## Goal

[rust2-ts](/nightly/ts/README.md) translates `moq-net`'s model layer, including the safe
`kio` and `kixel-net` paths, with a differential harness
and `frames.ts` workload, without regressing native Rust hot-path performance in `kio::log`
or `moq_net::model::frame::Segment`.

## Plan

✅ [December 11 decision](/quest/m4/ts-model/README.md). Translate the
feature-off implementation from the verified storage pin. Reject private
layout mappings and compiler-supplied replacement bodies.

- Keep the codec canary green, inline `Path`, wide `u128`, `SmallVec` as
  `rs.Vec` and supported pointer identity as JS identity. Check the epic's
  dependency inventory against the actual reachable graph.
- Make a rust2 fixture facade re-export the full `nightly/ts/moq/model.toml` root set.
  Cover both endpoints of origin, broadcast, track, group, frame and bandwidth,
  plus `cache::Pool`, `broadcast::Tracks` and `Timestamp`. Preserve
  all methods and impls the roots select. Reuse the facade if
  [ts-configless](/quest/m4/ts-configless.md) already retired the TOML invocation
  and its census-only `[bind]` entries. Keep default features off.
  Expose async reads via `kio::wait` over `group::Consumer::poll_read_frame`
  and `track::Subscriber::poll_recv_group` so the workload needn't pull in Tokio or sessions.
- Seed the model census with translation's discovered public exports, including
  dependency re-exports. Reserve the empty-root `every_item()` walk for whole-crate
  diagnostics. It scans local definitions and misses re-exported methods. Prove
  coverage with a refusal reachable only through a re-exported dependency method,
  checking the same Rust span in both modes.
- Translate the safe log and frame paths through the model, including
  publication, overlap validation, charging and sealing. Keep raw-pointer
  dereferences and arithmetic, unions and explicit allocation out of scope.
- Translate the model clock, `util::{Tasks, TasksWeak, TaskSet}` and `kio::Tasks`
  from source. Use generic std clock support for host reads, preserving
  kio's origin, captured clock and jitter. Support the reached boxed callbacks,
  polling, wakeups, weak handles and cancellation on drop in the translator.
  Close remaining safe-Rust gaps at the offending constructs with differential
  cases. Keep unsupported uses as compile errors with spans.

Require zero reported refusals in the model census (`--census` exits successfully
even with refusals), actual full translation and strict `tsc` in rust2 CI.
Verify a deliberately reached raw-pointer dereference is refused at its Rust
span. Extend the timestamp and prefix harness to compare all roots against
the same safe Rust build on identical scripted time, randomness and poll
schedules. For host clock reads use a wasm32-wasip1 Rust
reference with scripted imports, since wasm32-unknown-unknown lacks a clock.
Exercise compressed and plain frames, chunking,
retained slices across growth, conflicting overlap, eviction, expiry, errors,
wake and drop order. Run the async `frames.ts` producer/consumer workload through
the generated API, including pending reads and cancellation.

The shared `rs.ts` npm runtime still waits for two generated packages.

## Waiting

- moq-dev/moq: switch `rs/moq-net/src/model/flate.rs` from `flate2` to the published zlib crate/module (`rust2-zlib` or `rust2_web::zlib`, [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623)) so compressed frames translate with no `RUST2_TS_FLATE` or stock `flate2` mapping.

## Required

- [Safe storage](/quest/m4/ts-model/log.md) - native-tested moq pin, log and frame traces
- [zlib crate](/quest/m4/zlib/crate.md) - Rust-native compression crate/module replacing stock `flate2` lowering
- [Publish zlib crate](/quest/m4/zlib/publish.md) - publishes the crate so `moq-net` can depend on it
- [Config-optional CLI](/quest/m4/ts-release/cli-ergonomics.md) - discover the facade's public re-exports without a config
