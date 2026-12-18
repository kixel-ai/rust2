# [M] Narrow optional decoder state across async loop iterations

## Goal

Valid Rust that accumulates an optional decoder configuration across awaited packets compiles under strict TypeScript and matches native results, errors and drops.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Reduce the packet loop to a translator regression and fix the lost narrowing at its source. An unchecked non-null assertion would hide the empty path.

Reproduce TS2345 from [the audio case](https://github.com/kixel-ai/rust2/issues/1903) in a self-contained `nightly/ts/fixtures/` async fixture with `while let`, a borrow of the previous optional value, reassignment, a suspension point and a final `unwrap`. Trace the branch joins, moved or dropped locals and emitted TypeScript. Preserve the runtime guard across suspension and mutation without casting away `undefined`.

Run strict type checking and compare zero, one and multiple packets against native Rust, including the empty unwrap panic, inconsistent headers and drop order. Keep browser-specific code out of the translator.

## Closes

- [#1903](https://github.com/kixel-ai/rust2/issues/1903)
