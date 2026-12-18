# [M] Preserve filtered JSON discovery with multiline ignore reasons

## Goal

Filtered and partitioned Vango listings retain the exact selected names, ignore flags and reasons, source locations, kinds and counts even with malformed stock libtest escaping.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Use structured adapter discovery where available and a narrowly bounded stock-libtest path. Never guess an ambiguous selected record or grow argv with the suite.

Reproduce `runner_handles_multiline_ignore_reasons` with `-E 'test(=b)' -- --list -Z unstable-options --format=json`. [The filter implementation](https://github.com/kixel-ai/rust2/pull/1919) parses every line before selection in `harness/batch.rs`. Carry typed descriptor fields over the private adapter channel and serialize selected records once. For stock libtest, constrain recovery to the verified unescaped field and independently known selection. Fail on ambiguous boundaries, unrelated malformed input, duplicates or missing selected cases. Keep discovery within its existing deadline.

Check included and excluded multiline reasons, quotes, backslashes, event-like text, ignored cases and benchmarks. Parse the resulting JSON and compare discovery, order, locations and completion totals against descriptors and valid stock output. Exercise both adapter APIs, bootstrap disabled, empty and large selections. Keep ordinary direct libtest invocation unchanged.

## Closes

- [#1931](https://github.com/kixel-ai/rust2/issues/1931)
