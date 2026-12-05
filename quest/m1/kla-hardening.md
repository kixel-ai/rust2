# [M] Harden kla with default deadlock checks, search bounds, and zero-clone Disabled paths

## Goal

Cut a breaking `0.x` release of `kla` that fails on deadlocks by default in `check()` (matching TLC, requiring terminating models to opt out explicitly), adds `.max_states()` and `.max_depth()` safety bounds on `Checker`, rejects inconsistent `Weak`/`Strong` `Fairness<Class>` tags for the same class, eliminates deep `state.clone()` before `step()` returns `Disabled` (fixing the 35x throughput cliff on heap-backed states), and adds a cyclic-graph liveness benchmark.

Non-goals: multi-threaded BFS, disk-backed fingerprint storage, or symmetry reduction.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ take a breaking `0.x` bump in `kla` to fail on deadlocks by default in `check()` (matching TLC) alongside `.max_states()` / `.max_depth()`, `Fairness<Class>` consistency checks, and zero-clone `Disabled` paths (rejected: keeping `quiet()` defaulting to `Ok(())` with an opt-in `.no_deadlocks()` helper).

- **Default deadlock check (`kla/src/lib.rs`):** Make `Explore::quiet` fail with a deadlock violation by default when no event is enabled, so models with intentional terminal states explicitly override `quiet()` (or call a builder opt-out) instead of silently passing accidental deadlocks.
- **Runaway search bounds (`kla/src/lib.rs`):** Add `.max_states(n)` and `.max_depth(d)` on `Checker` returning a structured bound-exceeded error so agent-written models with under-bounded `Explore::events` never OOM shared hosts.
- **Avoid deep cloning before `Disabled` (`kla/src/lib.rs`):** Stop running `let mut next = state.clone();` before checking whether an offered event is disabled (e.g. via an optional `enabled(&self, event: &Self::Event) -> bool` default method or a check-before-clone pattern, plus documenting/enforcing it in `Explore::events`), and verify the throughput improvement on `Group spans` in `kla/bench/state-matching/`.
- **Fairness class consistency & self-loop visibility (`kla/src/liveness.rs`):** Error loudly if the same `M::Class` is returned as `Fairness::Weak(c)` in one state and `Fairness::Strong(c)` in another instead of keying `Graph::classes` on `Fairness<M::Class>` and silently splitting them; document (or flag) output-emitting self-loops in `steps_settle`.
- **Cyclic liveness benchmark (`kla/bench/state-matching/`):** Add at least one nontrivial cyclic state-machine workload (since all four existing `moq` workloads are acyclic) to exercise repeated strong-fairness Tarjan SCC splitting at scale.
- Document the `Hash` injectivity requirement prominently and bump `kla`'s `0.x` minor version cleanly (breaking change).
