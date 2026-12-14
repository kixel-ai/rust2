# [S] Avoid redundant work on vango's first unchanged test rebuild

## Goal

Identify why the first unchanged test rebuild reruns actions on the opt-in local corpus and eliminate unnecessary recompilation while preserving invalidation when inputs change.

## Plan

[The consumer benchmark](https://github.com/kixel-ai/rust2/pull/1771) measured 390G instructions and 49 of 599 actions rerun immediately after a cold build. The wiped-target restore that followed hit all 599 for 6G. Reproduce with `MOQ_PRO_DIR=~/work/moq.pro bench/build/vango.sh moq-pro`, isolate the first changed input in a public regression fixture, and compare against Cargo after both an unchanged run and a real edit. Keep checkout details local.

## Related

- [Explain cache misses](https://github.com/kixel-ai/rust2/pull/1778) - identify which input drove the rebuild
