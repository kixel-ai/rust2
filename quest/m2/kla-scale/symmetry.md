# [M] Opt-in symmetry canonicalization on Checker for safety and find

## Goal

`Checker::canonical(|state| ...)` deduplicates symmetric states by hashing and matching their canonical representative while keeping concrete states in the frontier so counterexamples and witnesses replay directly without tracking permutations, rejecting `.live()` at compile time via type state.

Non-goals: symmetry-reduced liveness or quotient-graph fairness checking, automatic permutation inference, or baking symmetry into `Explore`.

## Plan

Implements the symmetry canonicalization step of [Scale kla for 100M-state CPU model checking](/quest/m2/kla-scale/README.md) (decided 2026-12-04):

- **Settled API and compile-time liveness guard (`kla/src/lib.rs`, `kla/src/matching.rs`):**
  - Build on what parallel BFS ([kixel-ai/rust2#1418](https://github.com/kixel-ai/rust2/pull/1418)) added: `Checker<M, S>`'s safety-only state `kla::Safety`, which offers no `live()`, and the sharded visited set `matching::Seen` that `check`, `find`, and the parallel pass share.
  - ✅ Add `.canonical(f)` on `Checker` (taking a canonicalization closure mapping `&M` to a canonical `Eq + Hash` key or `M`) and transition `Checker` to the safety-only type state so `.live()` cannot be called on a symmetry-reduced checker at compile time (rejected: adding a default `Explore::canonical` method with a runtime error on `live()`).
  - Keeping `.canonical(...)` on `Checker` lets callers and differential tests run the exact same `Explore` model with and without symmetry to confirm identical safety verdicts.
- **Concrete-frontier, canonical-key matching:**
  - Hash (`Wide` 128-bit fingerprint) and compare (`Exact`) using the canonical representative `f(&next)`, while enqueueing the concrete `next` state in the frontier queue.
  - Because every queued state is a real concrete `Machine` value reached by concrete events from `init`, `step`, `events`, `transition`, `quiet`, and bounded trace replay all run unmodified with zero permutation tracking.
  - Compose cleanly with `.parallel()` / `.threads(n)` (requiring `F: Send + Sync` on parallel runs) and with `.exact()` (storing the canonical key for `Eq` comparison).
- **Verification and documentation:**
  - Differential tests on nontrivial symmetric state machines (such as multi-peer deduplication / message-exchange models modeled after `SubscribeDedup`) verifying state-space collapse, identical safety and symmetry-invariant `find` verdicts with and without `.canonical(...)`, valid replayed concrete counterexample traces when invariants break, and matching `(distinct, generated, depth)` counts between 1-thread and parallel runs.
  - Compile-fail doctest ensuring `.canonical(...).live(...)` does not compile, plus rustdoc on both `.canonical(...)` and `find()` explaining the symmetry precondition: `invariant()`, `quiet()`, and any `find()` goal must give the same answer for all states sharing a canonical key, while `events()`, `step()`, and `transition()` must be equivariant under symmetry renaming (corresponding renamed events preserve enabledness, successor canonical keys, and transition verdicts).
