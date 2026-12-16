# [XS] Default rust2-cancel to exhaustive pending-poll replay with a boundary cap

## Goal

Make `rust2-cancel` replay every pending poll per test by default (bounded by a sensible default `--max-boundaries` cap and opt-out `--first-only`, removing opt-in `--exhaustive`) so cancellation sweeps catch teardown bugs on second and later polls in loops, streams, and retries without requiring a flag.

Non-goals: changing cancellation instrumentation semantics in `cancel/src/lib.rs`, adding multi-task schedule permutation, or removing `--max-boundaries`.

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan` opt-in audit): ✅ flip `rust2-cancel` to exhaustive pending-poll replay by default with a default `--max-boundaries` cap and `--first-only` opt-out, removing `--exhaustive` (rejected: unbounded exhaustive default; keeping first-poll-per-span-chain default with opt-in `--exhaustive`).

- **CLI & runtime (`nightly/driver/cancel/src/cli.rs`, `cancel/src/lib.rs`):**
  - Enable `RUST2_CANCEL_EXHAUSTIVE=1` by default unless `--first-only` is passed, and remove `--exhaustive`.
  - Apply a sensible default boundary cap (e.g. `64`, or the lowest cap covering existing fixtures cleanly without timing out long suites; document the chosen default in `USAGE` and `cancel/README.md`) when `--max-boundaries` is omitted, while keeping explicit `--max-boundaries N` to raise or lower the cap (and allowing `--max-boundaries 0` or an explicit unbounded flag only if needed — prefer a clear `NonZeroUsize` cap matching the existing parser).
  - Keep `--first-only` setting first-pending-poll-per-span-chain deduplication for quick targeted sweeps.
- **Docs & tests (`cancel/README.md`, `nightly/driver/cancel/tests/sweep.rs`):**
  - Update [cancel/README.md](/cancel/README.md) and `nightly/driver/cancel/tests/sweep.rs` to verify default exhaustive replay catches a second-poll bug with zero flags, `--first-only` reproduces the deduplicated mode, and `--max-boundaries` bounds replay count.
