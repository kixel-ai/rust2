# [L] Level-synchronous multi-threaded safety BFS and compact 128-bit fingerprint table

## Goal

`Checker::parallel()` (using `available_parallelism()`) and `Checker::threads(n)` run level-synchronous multi-threaded BFS for `check()` and `find()` over a compact concurrent 128-bit fingerprint table (and sharded exact table in `.exact()` mode), rejecting `.live()` at compile time via type state while preserving single-threaded `distinct`, `generated`, `depth`, and deterministic shortest counterexamples.

Non-goals: multi-threading `live()`, requiring `Send + Sync` on `Machine` or `Explore`, narrowing fingerprints below 128 bits, disk spilling, or GPU kernels.

## Plan

Implements the parallel BFS and compact seen-set step of [Scale kla for 100M-state CPU model checking](/quest/m2/kla-scale/README.md) (decided 2026-12-04):

- **Settled API and type-state design (`kla/src/lib.rs`):**
  - ✅ Keep `Machine` and `Explore` free of `Send`/`Sync` bounds and default `kla::checker(init)` to 1 thread so `Rc`-backed models keep compiling and `cargo nextest` runs never oversubscribe shared hosts (rejected: multi-threaded by default with `Send + Sync` on `Machine`).
  - ✅ Add `.parallel()` (configless, uses `std::thread::available_parallelism()`, falling back to 1) and `.threads(n)` (explicit worker count) on `Checker`, requiring `M: Send + Sync` and `M::Event: Send` only on parallel runs.
  - ✅ Add a safety-only type-state parameter on `Checker` (reused by [symmetry canonicalization](/quest/m2/kla-scale/symmetry.md)) so calling `.live()` after `.parallel()` or `.threads(n)` is a compile error rather than a runtime panic (rejected: parallelizing `live()` and adding `Send + Sync` to `Property<M>`).
  - Implementation bounds: reject `n == 0` cleanly (via `NonZeroUsize` or panicking on `0`, settled in the PR), and require `Send + Sync` on `find()`'s goal closure (and `.canonical()`'s closure) on the parallel type state so closures crossing worker threads are sound.
- **Compact concurrent 128-bit fingerprint set (`kla/src/matching.rs`):**
  - Add a compact bucketed or sharded 128-bit fingerprint set for safety and `find` (avoiding `hashbrown::HashTable`'s 2x rehash RSS spikes and supporting concurrent multi-threaded insertion with minimal lock/atomic contention while keeping full 128-bit collision resistance). Leave `States<M, K, V>` untouched for `live()`'s `Graph::index`.
  - Support `.exact()` under parallel BFS via sharded exact tables so both matching modes work identically across 1 and N threads.
- **Level-synchronous parallel BFS and deterministic violations:**
  - Use `std::thread::scope` (no unnecessary external thread-pool dependency) to expand disjoint chunks of the current BFS level in parallel, deduplicate successors into the concurrent seen set, and assemble the next level's frontier.
  - ✅ Deterministic shortest violations via serial depth-bounded replay, best-effort admission order at `.max_states(n)` (rejected: sorting every level's admissions for deterministic `max_states`; nondeterministic tie-breaking among equally short violations): when any worker hits a violation, `find` witness, or bound in level `L` (including quiet/goal hits at depth `L` or outgoing step hits at depth `L + 1`), finish the current level so any depth-`L` hit beats a depth-`(L + 1)` hit, **drop the parallel visited table and frontiers**, and rerun the single-threaded depth-bounded replay (from [parentless-safety](/quest/m2/kla-scale/parentless-safety.md)) bounded to that hit's depth while keeping the caller's `.max_states(n)` cap. Return replay's first violation or witness, or its `Exceeded` result and trace if serial replay exhausts `.max_states(n)` first. That reproduces single-threaded `kla`'s exact counterexample by construction without relying on racy parallel parent indices.
  - Note on `Stats.queue`: level-synchronous parallel BFS measures peak frontier/level size rather than single-threaded `VecDeque`'s mixed-level peak, so parity promises cover `(distinct, generated, depth)` (not `queue`).
- **Verification and measurement:**
  - Differential tests comparing 1-thread vs `2`, `4`, and `8` threads across bound-free and `.max_depth()` runs (`check()`, `find()`, `exact()`, `Wide`, and `invariant`/`transition`/`quiet` violations) asserting identical `(distinct, generated, depth)` and identical shortest traces. For `.max_states(n)`, assert either `Exceeded` with `distinct <= n` or a valid shortest `Violation` with a replayable trace (avoiding flakes from best-effort boundary admission order). Add compile-fail doctests verifying `.parallel().live(...)` and `.threads(...).live(...)` do not compile.
  - Measure throughput scaling (1 vs N cores) and peak RSS (`Peak bytes/state`) before and after on `kla/bench/state-matching/` (including 10.97M-state `SendCreditStreams, four groups` and cyclic `abp`), recording results in the PR.

## Required

- [Drop parent pointers during safety BFS and replay traces on violation](/quest/m2/kla-scale/parentless-safety.md) - removes shared parent-table contention from safety BFS and provides bounded trace replay for parallel violations
