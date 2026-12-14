# [M] The binding benchmark's cases through the translation

## Goal

[The binding benchmark](/bench/ffi/README.md)'s handle, record, object, read and
payload cases run through the same model API in `rust2-ts` and `rust2-wasm` on
Node, Chromium and Firefox. Compare results before timing. These measurements
supplement the [browser benchmark](/quest/m4/wasm/README.md) once it and
`@rust2/std` boundary alignment land.

## Plan

The November 17 [codec and handoff decision](https://github.com/kixel-ai/rust2/pull/860#issuecomment-6947175990)
stands. Leave `just ts bench`'s routes and its hand-boundary `wasm2js` baseline
alone. The December 7 move into m3 keeps the model comparison after translation.

✅ Apply the [December 11 decision](/quest/m4/ts-model/README.md) to both
columns. Build the same moq revision, lockfile and facade with `fast` disabled.
Label the TypeScript route as including zlib-rs WASM. Count its module,
adapter, loading and buffer copies in shipped bytes, startup and timings as
applicable. The whole-model WASM route already includes its own codec.
Keep the exporter's normal pin independent.

The existing [TypeScript cases](/ffi/moq/bench/export.ts)
await reads that the fixture exposes only as polls with default features off.
Use the same async facade on both sides. Share the case bodies and vary imports
and module loading only. Include all support code in the measured bundles.

For `woken`, verify the first poll returns `Pending` on both routes before the
writer supplies the frame. Check values, payload bytes, errors and completion against the Rust export
before reporting any timings. Add the paired results to the TypeScript table
in `xtask/src/bench/ffi/report.rs`, naming the revision and overflow/debug checks on
each build. Keep distinct labels for any existing export at a different pin.

## Required

- [Model translation](/quest/m4/ts-model/translate.md) - generated model API and tested async facade
- [Shared TypeScript boundary](/quest/m4/ts-simplify/prune-std-and-boundary-ref.md) - common handles, bytes, disposal and async calls
