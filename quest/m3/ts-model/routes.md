# [M] The binding benchmark's cases through the translation

## Goal

[The binding benchmark](/bench/ffi/README.md)'s cases, which cross handles, records,
objects, reads, and payloads, run through `rust2-ts`'s translation of the same `moq` API too,
beside `rust2-wasm`'s TypeScript column there, in Node, Chromium, and Firefox, each case's
result matching the export's first. Following the 2026-12-04 reframe in
[the gate](/quest/m2/wasm/README.md) and the 2026-12-07 move into `m3/ts-model/`, these cases
serve as supporting measurements once `moq-net`'s model translates, without blocking the
WASM gate on `ts-model`.

## Plan

Decided with the maintainer on 2026-12-07 (`/quest-plan` in `rust2`): ✅ move this quest out
of `quest/m2/wasm/` into `quest/m3/ts-model/` so [the WASM gate](/quest/m2/wasm/README.md)
(and `moq-dev/moq`'s `@moq/net` WASM adoption) is not blocked on translating `moq-net`'s
model, while still running the `bench/ffi` model comparison once `translate.md` lands
(rejected: deleting `routes.md`; keeping `routes.md` inside `quest/m2/wasm/`).

Decided with the maintainer on 2026-11-17, on
[#860](https://github.com/kixel-ai/rust2/pull/860#issuecomment-6947175990):

- ✅ `just ts bench`'s routes land in `#860`, and this quest keeps only the binding
  benchmark's cases through the translation, blocked on translating the model (rejected:
  holding `#860` until the model translates; dropping these cases).
- ✅ The `wasm2js` route lowers the hand-boundary `wasm checked` build, which isolates the
  lowering's cost (rejected: teaching the generated binding to load a lowered `rust2-wasm`
  module, which needs a new `load` source and `i64` legalization on the binding).

- [#860](https://github.com/kixel-ai/rust2/pull/860) gave `just ts bench` its `rust2-wasm`
  and `wasm2js` routes, each route's build time and cold start, and the `wasm-checked`
  profile, so the codec's and the handoff's routes run the same checks. What is left needs
  `moq`'s model translated: the cases call `TrackProducer`, `GroupProducer`, `GroupConsumer`,
  `FrameFrame`, and `Timestamp` (`ffi/moq/bench/export.ts`), which no translation reaches
  until [translate.md](/quest/m3/ts-model/translate.md) lands.
- Translate with the model fixture's roots (`ts/moq/model.toml`) and port `export.ts`'s
  cases onto the translation's API, which [the gate](/quest/m2/wasm/README.md)'s 2026-11-12
  decision made the binding's too, so the port renames imports rather than rewriting calls.
- Report the translation as one more column in `bench/ffi/report.py`'s TypeScript table.
  The translation keeps the overflow checks the export's release build drops, so the
  report says which checks each column runs, as `just ts bench`'s does.

Public API: none.

## Required

- [Translate moq-net's model to TypeScript](/quest/m3/ts-model/translate.md) - the translation reaches the handles, groups, and frames the cases call
