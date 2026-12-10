# [M] Consolidate ts/fixtures/lang/* without regressing #474 isolation

## Goal

Cut warm `rust2-ts` CI compile/translation CPU across `ts/fixtures/lang/*`'s ~70 separate Cargo workspace crates (~225s / 41 slow `lang::*` tests on `nixos`) by grouping only analysis-independent modules into shared fixture crates while keeping per-module `expected/` snapshots and separate crates where whole-crate analyses interact—partially superseding `#474`'s one-crate-per-module layout without reintroducing its merge-conflict churn or hiding analysis bugs.

Non-goals: changing `rust2-ts` translation semantics, dropping any fixture case, or modifying `ffi/tests/` (already landed in [kixel-ai/rust2#1557](https://github.com/kixel-ai/rust2/pull/1557)).

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ plan the remaining `ts/fixtures/lang/*` half of [kixel-ai/rust2#1552](https://github.com/kixel-ai/rust2/issues/1552) in `m1` alongside [kixel-ai/rust2#1557](https://github.com/kixel-ai/rust2/pull/1557) (`ffi/tests/runtime.rs` and `ffi/tests/loom.rs`, merged in `8e4147bde4`). This supersedes `#474`'s (`quest/m0/checks/fixture-layout.md`, 2026-11-01) one-crate-per-module rule only where per-module snapshots and whole-crate analysis isolation are preserved; keep the trade-off explicit against `#474`'s 43/71 merge-conflict history and targeted `just ts test lang::<mod>` workflow.
Amended 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ promoted from `m1` to `m0` as a high-leverage CI velocity win (~225s warm CI CPU paid on every `ts/` run).

- **Audit whole-crate analysis and manifest isolation first**: inspect `ts/fixtures/lang/*` and `ts/tests/fixtures.rs` (`snapshotted()` at `ts/tests/fixtures.rs:292-305`) to separate crates that MUST stay standalone:
  - distinct `ts.toml` flags, `Cargo.toml` dependencies/profiles, or deliberate refusal/panic modes;
  - modules where `ts/src/lower/mod.rs:408-455`'s remaining whole-crate passes (`cloned` closure constructors, `hooked` panic hooks, `cyclic`/`weak_pointers`, or `slices`) would interact across merged modules (note: the old whole-crate copy fixpoint in `copy.rs` was already deleted by `cut-opts-and-unsafe`, so `ts/README.md:1306-1307`'s old `share` rationale is stale).
- **Keep per-module snapshots & targeted filtering**: inside any grouped crate, keep per-module `expected/` snapshot outputs and module-scoped test filtering (`just ts test lang::<mod>`) rather than one monolithic shared snapshot so concurrent PRs touching different `lang` modules do not collide in the merge queue. Explicitly review and accept any expected snapshot diff caused by grouping before landing.
- **Measure**: record before/after `just ts test` CPU seconds and wall time on a warm `rust2-ts` edit, and verify full differential parity.
- **Issue ownership**: [kixel-ai/rust2#1557](https://github.com/kixel-ai/rust2/pull/1557) already merged (`8e4147bde4`), so landing this quest completes [kixel-ai/rust2#1552](https://github.com/kixel-ai/rust2/issues/1552).

## Closes

- [#1552](https://github.com/kixel-ai/rust2/issues/1552)
