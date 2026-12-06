# [M] Replace kla::Trace per-step state clones with streaming event replay

## Goal

Replace `kla::Trace`'s per-step state clones (`Vec<Step<M>>`) with `init: M` plus `events: Vec<M::Event>` and streaming replay in a breaking `0.4.0` release, so trace memory stays `O(depth)` events plus `O(1)` state and [PR #1364](https://github.com/kixel-ai/rust2/pull/1364)'s `max_states`/`max_depth` bounds actually prevent OOM on growing states. Non-goal: adding any overhead to passing searches.

## Plan

Decided 2026-12-06 (maintainer, `/quest-import` on [#1379](https://github.com/kixel-ai/rust2/issues/1379)):

- ✅ Replace `pub steps: Vec<Step<M>>` with `init: M` + `events: Vec<M::Event>` (and `cycle: Option<Vec<M::Event>>` on `Violation`), expose a streaming replay cursor/visitor lending `&M` and `&[M::Output]` alongside explicit eager materialization, and cap/summarize `Display`/`Debug` on very long traces so panic output does not still expand to `O(depth^2)` characters (rejected: streaming full untruncated `Display`/`Debug` on arbitrarily long traces).

Implementation notes:

- On `HEAD`, `kla/src/lib.rs:181-197` clones `M` into every `Step` (`O(depth^2)` memory when state grows per step), directly contradicting `kla/src/lib.rs:21-23`'s documented `max_states`/`max_depth` OOM guard.
- Resolve concrete liveness stem and cycle events in `kla/src/liveness.rs:583-627` before dropping `Graph`, so replay needs only `M: Machine` (not `Explore`).
- Bump `kla/Cargo.toml` to `0.4.0` (breaking change while `0.x` with no outside users), update `kla`'s tests and README, and add a regression test with a growing state under `max_depth`/`max_states` proving bounded peak trace memory.

## Closes

- [#1379](https://github.com/kixel-ai/rust2/issues/1379)
