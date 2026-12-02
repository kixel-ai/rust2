# [S] Check the event and outputs of a kla model transition

## Goal

`kla` passes each step's event and emitted `Vec<Self::Output>` into `Explore::transition`, and records each step's outputs in `Trace` and `Violation` so models assert output invariants without stuffing output history into state.

Non-goal: changing `Machine::step`.

## Plan

`kla::Machine` requires `type Output: fmt::Debug` and `step(&mut self, event, out: &mut Vec<Self::Output>)`, and `search()` in `kla/src/lib.rs` allocates and populates `out` on every step, then discards it. `Explore::transition(&self, next: &Self)` sees only old and new states, and `Trace::steps` / `Violation::cycle` drop outputs during replay.

Note: `search()` already calls `transition` before `record.visit` (`kla/src/lib.rs:308`), so transitions into already-visited states are already checked; still add a regression test covering two events reaching the same state with different outputs.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Land this breaking API change before publishing `kla 0.1.0` ([publish kla](/quest/m1/kla-publish.md) requires this quest), so `moq` starts on the final API with no immediate `0.1` to `0.2` break (rejected: publishing `0.1.0` first and shipping this as `0.2.0`).

Guidance:

- Extend `Explore::transition` to receive `(&self, event: &Self::Event, next: &Self, out: &[Self::Output]) -> Result<(), &'static str>` (keeping the default `Ok(())` impl).
- Keep step outputs in `Trace::steps` and `Violation::cycle` (consider a `Step<M>` struct vs tuple for readability) and format them cleanly in `Display` / failure output, keeping `liveness.rs::replay` consistent.
- Cover output-only violations, event-dependent violations, and two distinct events reaching the same already-visited state with different outputs in unit tests.

## Closes

- [#1179](https://github.com/kixel-ai/rust2/issues/1179)

## Related

- [Publish kla to crates.io](/quest/m1/kla-publish.md) - waits on this breaking API change before publishing `0.1.0`
