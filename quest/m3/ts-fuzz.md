# [S] Fuzz the translation against wasm

## Goal

A coverage-guided fuzzer (such as Jazzer.js) drives the codec fixture's `run(&[u8])`
through the translation, with its wasm32 build as the oracle in the same process
(`nightly/ts/tests/differential.ts`), and a nightly salt varies the differential tests' per-case
seeds, printing it so a failure reproduces.

## Plan

Decided 2026-11-18 and 2026-12-10 (maintainer): ✅ kept in `m3` (low priority behind `m1`/`m2`; old kill-switch `Required` on `m2/wasm` dropped on 2026-12-10). Coverage over the runtime reaches edges such as the switch to two-word integers at 2^53.

Public API: none.
