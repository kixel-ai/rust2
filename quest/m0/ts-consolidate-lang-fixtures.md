# [M] Consolidate ts/fixtures/lang/* into themed multi-module crates

## Goal

Cut `rust2-ts`'s per-crate translation, `tsc`, and Node floor across `ts/fixtures/lang/*`'s ~74 single-module crates, paid by every `ts/src` edit, by grouping their modules into ~12–15 themed multi-module crates, each with one `Cargo.toml`, `ts.toml`, `expected/` snapshot directory, `caller.ts`, and test, partially superseding `#474`'s one-crate-per-module layout.

Non-goals: changing `rust2-ts` translation semantics, dropping any fixture case (every case still runs and is asserted), or modifying `ffi/tests/` (already landed in [kixel-ai/rust2#1557](https://github.com/kixel-ai/rust2/pull/1557)).

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ plan the remaining `ts/fixtures/lang/*` half of [kixel-ai/rust2#1552](https://github.com/kixel-ai/rust2/issues/1552), superseding `#474`'s one-crate-per-module rule.
Amended 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ promoted from `m1` to `m0` as a high-leverage CI velocity win.
Decided 2026-12-11 (maintainer, `/quest-advice`): ✅ consolidate into ~12–15 themed multi-module crates, each with one Cargo.toml, ts.toml, expected/ snapshot dir, caller.ts and one test (rejected: per-module snapshots and lang::<mod> filtering inside grouped crates, because rust2-ts's name census walks the whole crate so siblings' snapshots churn, and per-module tests need cross-process step locking).

- **Isolate what whole-crate analyses couple**: keep `panics` standalone (the crate-wide `hooked` panic-hook pass in `ts/src/lower/mod.rs`'s `settle`, its `hook` feature's dependencies, and its `edition2018` path dependency), and keep `counts`, whose `Weak::as_ptr` the `cyclic`/`weak_pointers` passes check against every `new_cyclic` in the crate, apart from `borrows`, `dyns`, and `locks`, which call `new_cyclic`. `cloned` and `slices` work per `DefId` and per private field, so they need no isolation.
- **Balance wall time**: don't merge the already-large crates (`shapes`, `dyns`, `collections`, `hashes`, `iters`) or the heavy Node sweeps (`ints`, `ends`) into one straggler; measure each module's translation and Node CPU to place them.
- **Keep coverage**: merge each group's callers into one `caller.ts`, keep `snapshotted()`'s harness and std-output coverage on the crates holding `boxes`, `iters`, `shapes`, and `collections`, and have `ts/tests/differential.ts` name a failing input's `<mod>::<case>`.
- **Docs**: update `ts/README.md`'s fixture layout and `ts/fixtures/Cargo.toml`'s members comment.
- **Measure**: before/after `just ts test` wall and CPU (rerunnable script, through `nix develop --command quest gate`) unchanged, after a 1-line `ts/src` edit (output-preserving and output-changing), and after a 1-module fixture `.rs` edit.

## Closes

- [#1552](https://github.com/kixel-ai/rust2/issues/1552)
