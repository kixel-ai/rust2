# [M] Reduce redundant builds in Vango's affected-test integration suite

## Goal

Vango's affected-test suite does less total work at the existing slow threshold while retaining end-to-end selection, reindexing and real relink coverage.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Reuse only immutable fixture prerequisites. Splitting cases can lower individual times while increasing total compiler work.

Measure `affected_scope_and_relinks` and `affected_reindex` in `vango/crates/vango/tests/affected.rs` from a clean start, both alone and concurrently under `just vango test`. Count compiler and coverage-producer invocations and separate setup, instrumentation, linking and execution CPU and elapsed time. Rebaseline across selection modes, reindexing and finalizers when [the scheduled verification split](https://github.com/kixel-ai/rust2/pull/1964) lands. Compare the same combined scenarios on both sides.

Share identical setup inputs and built prerequisites where the measurements show duplication. Give each scenario private writable sources, targets, Git history, verdicts and coverage indexes. Keep real clean index production, repeated edits, cross-worktree and main changes, stale or missing evidence, finalizers, and the [forced dirty relink](https://github.com/kixel-ai/rust2/pull/1984) after the selection checks. Exercise both selected and excluded cases and verify the suite catches deliberately stale index reuse.

Report rerunnable before and after measurements for the entire suite and its slowest cases. Preserve the traced shard's coverage and deadlines.

## Hosts

- linux - GNU ELF coverage and user namespaces

## Closes

- [#1969](https://github.com/kixel-ai/rust2/issues/1969)

## Related

- [Dirty coverage](/quest/m1/vango/dirty-coverage.md) - changes production reuse of instrumented links
- [Nested build timing](/quest/m0/vango-nested-build-time.md) - covers runner scheduling and timeout scenarios
