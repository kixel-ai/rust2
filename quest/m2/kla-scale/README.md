# Scale kla for 100M-state CPU model checking

## Goal

Scale `kla` on multi-core CPUs so ~100M-state `moq` models (such as `SubscribeAccounting` and `SubscribeDedupThree`) run in seconds and low RAM, by dropping parent pointers during safety BFS (replaying a depth-bounded trace on failure), adding level-synchronous multi-threaded BFS over a compact concurrent 128-bit fingerprint table, and adding opt-in symmetry canonicalization; non-goals are GPU/CUDA kernels, `no_std`/`Copy`-only state restrictions, disk spilling, and narrowing fingerprints below 128 bits.

## Plan

Decided with the maintainer on 2026-12-04 (`/quest-plan` in `rust2`, triggered by evaluating `warpspec`'s GPU TLA+ checker against `kla`):

- ✅ **Scope (CPU scale-up: parentless safety BFS, multi-threaded compact table, and symmetry):** `kla` checks production `std` Rust state machines (`Vec`, `BTreeMap`, heap-backed histories) and already gets the compiled-Rust speedup over TLC (250x to 2,900x over single-worker TLC on `SendCredit.tla`). Scaling on CPU directly unblocks retiring `moq`'s largest TLA+ configs (`SubscribeAccounting.cfg` at 93.8M states, `SubscribeDedupThree.cfg`, `ResumeReader.cfg`, `Evict.cfg`, `SkipThree.cfg`) onto `kla` while keeping full `std` Rust support and 128-bit fingerprints (rejected: single-threaded safety memory only; adding an opt-in `no_std + Copy` GPU spike via `cuda-oxide`; dropping).
- ✅ **Threading API and defaults (opt-in `.parallel()` and `.threads(n)` on `Checker`, default 1 thread):** `Machine` and `Explore` stay free of `Send`/`Sync` bounds so `Rc`-backed models keep working, and unit tests running under `cargo nextest` never oversubscribe shared hosts. `.parallel()` uses `available_parallelism()` for a configless opt-in and `.threads(n)` sets an explicit cap; both require `M: Send + Sync` and `M::Event: Send` only on the parallel builder methods and reject `.live()` at compile time via type state (rejected: multi-threaded by default with `.threads(1)` opt-out and `Send + Sync` bounds on `Machine`).
- ✅ **Parallel scope (safety `check()` and `find()` only; keep `live()` single-threaded):** avoids changing `Property<M>` closure bounds (`Box<dyn Fn(&M) -> bool>`) and keeps `live()`'s state-graph recording and Tarjan SCC pruning simple (rejected: also parallelizing `live()`'s BFS graph discovery).
- ✅ **Symmetry API (`.canonical(|s| ...)` on `Checker`, compile-time refusal on `live()`):** canonicalizing only the visited-set key while keeping concrete states in the frontier lets counterexamples replay directly without tracking group permutations, lets differential tests compare the same `Explore` model with and without symmetry, and makes unsound symmetry+liveness unrepresentable at compile time via type state (rejected: default `Explore::canonical` method with a runtime refusal on `live()`).
- ✅ **Parallel determinism (deterministic shortest violations via serial depth-bounded replay, best-effort admission order at `max_states`):** zero hot-path overhead on passing runs, reproducible counterexamples matching single-threaded `kla` by construction when a rule breaks (including quiet-before-deeper-step priority), and no per-level sort penalty just for `.max_states(n)` (rejected: fully deterministic level-sorted admissions everywhere; nondeterministic tie-breaking among equally short violations).

Note on overlaps: [kixel-ai/rust2#1364](https://github.com/kixel-ai/rust2/pull/1364) (`kla-hardening`) already covers zero-clone `Disabled` refusals, and [kixel-ai/rust2#1379](https://github.com/kixel-ai/rust2/issues/1379) tracks lazy/streamed `kla::Trace` materialization independently of BFS parent storage.

## Required

- [Harden kla with default deadlock checks, search bounds, and zero-clone Disabled paths](/quest/m1/kla-hardening.md) - lands `kla 0.3`'s `Error`/`Exceeded`, search bounds, and zero-clone refusal loop before scaling changes modify `kla/src/lib.rs`
