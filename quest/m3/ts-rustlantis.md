# [M] Translate random MIR programs

## Goal

[Rustlantis](https://dl.acm.org/doi/10.1145/3689780) generates random MIR programs nightly;
each one rust2-ts translates must print what native Rust prints, and a refused program is
filtered out. A report lists which MIR constructs the differential fixtures cover.

## Plan

Decided 2026-11-18 and 2026-12-10 (maintainer): ✅ kept in `m3` (low priority behind `m1`/`m2`; old kill-switch `Required` on `m2/wasm` dropped on 2026-12-10). It tests the control-flow structuring in `driver/src/cfg.rs` and rust2-ts's temporary folding in `ts/src/lower/mir/`.

Public API: none.
