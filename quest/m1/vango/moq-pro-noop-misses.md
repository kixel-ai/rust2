# [S] Root-cause and fix moq-pro no-op rebuild misses in vango

## Goal

Keep `vango`'s built-in `opt-level = 1` default for third-party dev target dependencies (with host units at `0`), and root-cause and fix the unexplained `moq-pro` no-op rebuild miss where the first unchanged rebuild reran `49 of 599` actions (`390G` instructions, `11.2 s`; [bench/build/README.md](/bench/build/README.md#opt-in-consumer-baselines)).

Non-goals: changing `vango`'s built-in `opt-level = 1` target / `0` host dev profile policy (`unit.rs:511` already merges units with identical profiles and dependencies; the `558 -> 853` action delta on `moq` reflects that intentional host/target profile split).

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit, rescoped after `/quest-review`): ✅ keep `vango`'s built-in `opt-level = 1` target / `0` host policy as-is and rescope this quest strictly to root-causing and fixing `moq-pro`'s `49 of 599` unchanged rebuild misses (rejected: reverting `opt-level = 1` default to `0`; chasing a non-bug in `unit.rs:511`; dropping the `moq-pro` miss investigation).

- **Reproduce and diagnose:** run `bench/build/vango.sh moq-pro` locally and inspect `vango explain --last --json` for the 49 rerun actions on the first unchanged rebuild to identify the unstable stamp, key, build-script output, or path input causing misses.
- **Fix and regress-test:** fix the root cause in `vango` and add a focused regression test in `vango/crates/vango/tests/build.rs` covering the exact pattern.
- **Measure before and after:** rerun `bench/build/vango.sh moq-pro` and record zero-rerun no-op counts and instructions in [bench/build/README.md](/bench/build/README.md).
