# [XS] Fix React Native Symbol.dispose under Metro inlineRequires

## Goal

Define `[Symbol.dispose]()` in React Native and web runtimes safely regardless of Metro or bundler `inlineRequires` evaluation order, and remove the inaccurate `"sideEffects": false` flag from `@rust2/std`'s `package.json`, so Hermes disposal works and all four React Native nightly jobs pass. Non-goal: unrelated changes to `@rust2/std`'s public API.

## Plan

Culprit PR: [PR #1147](https://github.com/kixel-ai/rust2/pull/1147) moved the `Symbol.dispose` polyfill from `rt.ts` into `ffi/runtime/std.ts:11`.

- In `ffi/runtime/rt.rn.ts`, `Handle.prototype[Symbol.dispose]` (line 84) and `Wakes.prototype[Symbol.dispose]` (line 110) evaluate before the first runtime reference to `@rust2/std` (`const kit = ...` at line 197). Under Metro's default `inlineRequires`, `require("@rust2/std")` runs after both class definitions, defining methods on string key `"undefined"` on Hermes and causing `TypeError: Object not disposable at __using` and `TypeError: undefined is not a function at _free`.
- `ffi/runtime/rt.ts:469` has the same ordering fragility under `inlineRequires` or tree-shaking bundlers, and `ffi/runtime/std.json:12` falsely sets `"sideEffects": false` despite `std.ts:11` mutating `Symbol.dispose`.
- Either export the dispose symbol from `@rust2/std` (forcing evaluation before `Handle`/`Wakes` class bodies) or ensure `Symbol.dispose` is defined before `Handle`/`Wakes` in `rt.rn.ts` and `rt.ts`, and update `ffi/runtime/std.json`'s `sideEffects` field.
- Add a regression test exercising `rt.rn.ts` / `rt.ts` when `Symbol.dispose` is absent before module load (simulating `inlineRequires`), and verify the React Native `moq` stand-in and `api` tests.

## Closes

- [#1380](https://github.com/kixel-ai/rust2/issues/1380)
