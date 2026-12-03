# [M] Ship 128-bit and exact state matching in kla

## Goal

Safety and liveness use 128-bit fingerprints by default and offer exact equality on request, including state lookups during witness replay.

## Plan

Apply the [maintainer’s selection](https://github.com/kixel-ai/rust2/pull/1234#issuecomment-7353716093) to `Visited`, the liveness graph index and replay. Document the residual collision risk and why equal hash input for unequal states requires exact matching. Reuse the [measurement report’s fixture and moq workloads](../../kla/bench/state-matching/README.md) to recover the hidden violation and cycle in exact mode and compare counts and verdicts. Coordinate replay changes with [transition outputs](https://github.com/kixel-ai/rust2/pull/1227).

## Closes

- [#1249](https://github.com/kixel-ai/rust2/issues/1249)
