# [M] Drop parent pointers during safety BFS and replay traces on violation

## Goal

`kla::Checker::check()` stores zero per-state parent or event entries during the main breadth-first search and reconstructs the exact same shortest `Violation` or `Exceeded` trace via a depth-bounded replay only when a rule breaks or a search bound triggers, cutting peak memory and allocation overhead on passing safety runs without changing `check()`'s public API or verdicts.

Non-goals: changing `kla::Trace`'s public representation (tracked separately in [kixel-ai/rust2#1379](https://github.com/kixel-ai/rust2/issues/1379)), parallelizing BFS, or changing `live()`'s state-graph recording.

## Plan

Implements the parentless safety BFS step of [Scale kla for 100M-state CPU model checking](/quest/m2/kla-scale/README.md) (decided 2026-12-04):

- **Drop `nodes` on the `check()` happy path (`kla/src/lib.rs`):**
  - Today `search()` pushes a `Node { parent: u32, event: Option<M::Event> }` for every distinct state, costing ~12 to 24+ bytes/state (and cloning every `M::Event`) even though passing safety checks never build a trace.
  - Omit `nodes` entirely during `check()`'s BFS, keeping only the visited table, the frontier queue, and per-level counters (`stats.distinct`, `stats.generated`, `stats.depth`, `stats.queue`).
  - Keep compact parent tracking in `find()` (where finding a witness is the expected path) and in `live()` (which already stores the state graph and uses node indices for stem depths).
- **Depth-bounded replay on failure or bound exceeded:**
  - When `check()` hits a broken `invariant`, `transition`, `quiet` rule, or `.max_states()` / `.max_depth()` bound at depth `d`, record the failing depth/target and run a depth-bounded replay up to depth `d` to reconstruct the identical shortest trace (preserving `kla`'s tie-breaking order: quiet/deeper ordering within the breaking level, earliest `(parent, event)` path).
  - During replay (and in `find()`), store compact `(parent: u32, event_idx: u32)` entries (8 bytes/state, zero `M::Event` clones in the parent table) and re-derive the concrete event from `events()` at trace reconstruction time.
- **Verification and measurement:**
  - Add unit and differential tests verifying that parentless `check()` returns identical `Stats`, `Violation` (for initial invariant, later invariant, transition, quiet/deadlock, and quiet-before-deeper-step tie-breaking), and `Exceeded` (`max_states`, `max_depth`) traces in both 128-bit `Wide` and `exact()` modes.
  - Measure before and after peak RSS (`Peak bytes/state`) and throughput on `kla/bench/state-matching/` (especially 10.97M-state `SendCreditStreams, four groups` and heap-backed `abp`), recording results in the PR.

## Required

- [Harden kla with default deadlock checks, search bounds, and zero-clone Disabled paths](/quest/m1/kla-hardening.md) - settles `Error`/`Exceeded`, default deadlocks, and zero-clone refusals before restructuring `search()`
