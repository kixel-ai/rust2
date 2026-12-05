# [L] Level-synchronous multi-threaded safety BFS and compact 128-bit fingerprint table

## Goal

`Checker::parallel()` (using `available_parallelism()`) and `Checker::threads(n)` run level-synchronous multi-threaded BFS for `check()` and `find()` over a compact concurrent 128-bit fingerprint table (and sharded exact table in `.exact()` mode), rejecting `.live()` at compile time via type state while preserving single-threaded `distinct`, `generated`, `depth`, and deterministic shortest counterexamples.

Non-goals: multi-threading `live()`, requiring `Send + Sync` on `Machine` or `Explore`, narrowing fingerprints below 128 bits, disk spilling, or GPU kernels.

## Plan

Implements the parallel BFS and compact seen-set step of [Scale kla for 100M-state CPU model checking](/quest/m2/kla-scale/README.md) (decided 2026-12-04):

- **Settled API and type-state design (`kla/src/lib.rs`):**
  - ✅ Keep `Machine` and `Explore` free of `Send`/`Sync` bounds and default `kla::checker(init)` to 1 thread so `Rc`-backed models keep compiling and `cargo nextest` runs never oversubscribe shared hosts (rejected: multi-threaded by default with `Send + Sync` on `Machine`).
  - ✅ Add `.parallel()` (configless, uses `std::thread::available_parallelism()`, falling back to 1) and `.threads(n)` (explicit worker count; panics loudly on `n == 0` or rejects via `NonZeroUsize`, keeping misuse unrepresentable) on `Checker`, requiring `M: Send + Sync` and `M::Event: Send` only on those parallel methods.
  - ✅ Add a safety-only type-state parameter on `Checker` (reused by [symmetry canonicalization](/quest/m2/kla-scale/symmetry.md)) so calling `.live()` after `.parallel()` or `.threads(n)` is a compile error rather than a runtime panic (rejected: parallelizing `live()` and adding `Send + Sync` to `Property<M>`).
- **Compact concurrent 128-bit fingerprint table (`kla/src/matching.rs`):**
  - Replace `hashbrown::HashTable` on the `Wide` 128-bit path with a compact bucketed or sharded 128-bit fingerprint table (avoiding `HashTable`'s 2x rehash RSS spikes and supporting concurrent multi-threaded insertion with minimal lock/atomic contention while keeping full 128-bit collision resistance).
  - Support `.exact()` under parallel BFS via sharded exact tables so both matching modes work identically across 1 and N threads.
- **Level-synchronous parallel BFS and deterministic violations:**
  - Use `std::thread::scope` (no unnecessary external thread-pool dependency) to expand disjoint chunks of the current BFS level in parallel, deduplicate successors into the concurrent seen set, and assemble the next level's frontier.
  - ✅ Deterministic shortest violations at the breaking level, best-effort admission order at `.max_states(n)` (rejected: sorting every level's admissions for deterministic `max_states`; nondeterministic tie-breaking among equally short violations): when any worker finds a violation or `find` witness in a level, complete the level's checks and pick the lexicographically smallest `(parent_index, event_index)` violation, then reconstruct the shortest trace via bounded replay so parallel `check()`/`find()` matches single-threaded counterexamples identically.
- **Verification and measurement:**
  - Differential tests comparing 1-thread vs `2`, `4`, and `8` threads across `check()`, `find()`, `exact()`, `Wide`, violations (`invariant`, `transition`, `quiet`), and `.max_depth()`/`.max_states()`; compile-fail doctest verifying `.parallel().live(...)` and `.threads(...).live(...)` do not compile.
  - Measure throughput scaling (1 vs N cores) and peak RSS (`Peak bytes/state`) before and after on `kla/bench/state-matching/` (including 10.97M-state `SendCreditStreams, four groups` and cyclic `abp`), recording results in the PR.

## Required

- [Drop parent pointers during safety BFS and replay traces on violation](/quest/m2/kla-scale/parentless-safety.md) - removes shared parent-table contention from safety BFS and provides bounded trace replay for parallel violations
