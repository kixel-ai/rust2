# [L] Collect exact dirty coverage without a second full link

## Goal

Repeated edits collect the same reached functions as a normally linked instrumented test at lower total CPU cost. Incomplete evidence never yields a reusable verdict.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Retain a clean instrumented baseline separate from the ordinary executable. Reconcile both guard and PC ranges when splicing dirty definitions. Keep current selection when correctness or savings cannot be established.

[Default selection](https://github.com/kixel-ai/rust2/pull/1950) keeps the expensive dirty build off the default path. `harness/affected.rs` builds the paired image in a temporary tree. Key and retain its immutable artifacts by matching source, target, toolchain, runtime, instrumentation and link inputs. Patch a private copy. In `splice/elf.rs` and `preload/coverage.rs`, give patched guards an unambiguous mapping to their own PC entries, accounting for relocated PCs, replaced code, early calls and finalizers. Never index new segments relative to the old guard start without proving range and alignment. Reject stale, incomplete or ambiguous mappings and traces.

Compare exact per-case reached sets against a normally relinked SanCov oracle across repeated edits, new and removed callees, indirect calls and teardown. Exercise truncated evidence and a deliberately wrong mapping. Measure end-to-end CPU and instructions with `bench/build/vango-affected.sh` on the repeated moq-net edit, including baseline cost. If the approach fails either condition, retain existing selection, record the evidence and leave this quest and its issue open for a maintainer decision. Verdict reuse stays blocked.

## Hosts

- linux - native GNU ELF and SanCov

## Closes

- [#1951](https://github.com/kixel-ai/rust2/issues/1951)

## Related

- [Local verdict reuse](/quest/m1/vango/affected-default-and-verdict-cache.md) - requires proven dirty evidence
