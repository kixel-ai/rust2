# [M] Bring the moq stand-in's JSR package back under its 95% alert

## Goal

Find what rust2 added to the moq stand-in's JSR web package on 2026-12-08 and bring the package back under the stand-in's 95% alert of JSR's 20 MiB cap, so the nightly `Binding packages / moq stand-in / web` job passes with room for moq's own growth. Non-goals: raising the alert again, and splitting the package per crate, which [moq-packages](/quest/m1/ffi-rs/moq-packages.md) owns.

## Plan

Found by the 2026-12-11 triage of scheduled Nightly run [48899499999](https://github.com/kixel-ai/rust2/actions/runs/48899499999) (`971c7a8c`): `@kixel-ai/moq-ffi@0.0.0 is 19959733 bytes, 95.18% of jsr's 20.00 MiB cap, over the 95% threshold`.

Evidence, with the moq pin unchanged at `ad55afde` since [#1284](https://github.com/kixel-ai/rust2/pull/1284):

| When | rust2 | JSR package |
|---|---|---:|
| 2026-12-07, measured in [#1459](https://github.com/kixel-ai/rust2/pull/1459) | `a704207e3` | 18.33 MiB (91.63%) |
| 2026-12-08 through 2026-12-10 nightlies | `a93e1a25`, `2d8816e3`, `ee5f8abb` | 19,952,125 bytes (95.14%) |
| 2026-12-11 nightly | `971c7a8c` | 19,959,733 bytes (95.18%) |

- #1459 found rust2's own changes had added almost nothing until then and raised the alert from 90% to 95% for moq's growth. One day later rust2 alone added 0.70 MiB, in a window (`a704207e3..a93e1a25`) holding [#1519](https://github.com/kixel-ai/rust2/pull/1519) (hash collections, `Arc`, `i128`, nested `Option`, inner `Result` in every binding) and [#1528](https://github.com/kixel-ai/rust2/pull/1528).
- The 4.8% left under the hard cap is 0.96 MiB: less than the 2.3 MiB the last moq pin refresh added, so the next one cannot publish.

Decided 2026-12-06 (maintainer, on the first quest of this name, which #1459 finished): bisect and fix any unintended regression, shrink Wasm or generated TypeScript only if needed, and hold the stand-in's alert at 95% while moq-packages is open (rejected: an alert at 100%). Past 95%, shrinking is needed.

Steps:

- Package the wasm32 stand-in (`package.py web`, the nightly's command) at `a704207e3` and `a93e1a25`, bisect between them, and break the growth down by file kind (Wasm module, generated TypeScript, runtime), as #1459 did.
- Fix what was unintended. For what the new types need, cut its size: glue monomorphized per collection or `Option` nesting that one shared helper can serve, and generated TypeScript repeated per type.
- Validate with the same packaging command under the 95% alert, and record the new size beside #1459's rows in `bench/ffi/README.md`.

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - drops the stand-in's 95% exception once the package splits
