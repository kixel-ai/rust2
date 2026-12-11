# [XS] Trim the remaining check ts and driver-edit ts test work

## Goal

Settle what remains after [PR #1581](https://github.com/kixel-ai/rust2/pull/1581) made `ts/tests/fixtures.rs` replay its translation, native wasm32, `tsc`, and Node steps from content-keyed stamps (unchanged `just ts test` 3.4 s / ~21 CPU-s, a one-line `ts/src` edit 23–26 s / 232–258 CPU-s): the `check ts` trims the original plan listed, and the driver-edit floor above its <180 CPU-s / <15 s goal.

## Plan

- **`check ts` trims (`ts/justfile`)**, if kept: skip `bun install --frozen-lockfile --ignore-scripts --filter @moq/net` when `.work/moq/node_modules` carries a stamp matching `.work/moq/bun.lock`, and under `just ci` skip `cargo clippy` on the standalone `fixtures/{model,bindgen,encoder}` workspaces when neither their sources, manifests, lockfiles, nor the nightly toolchain changed (keeping `just ts check` full). Measured warm on PR #1581's host: `bun install` 20 ms, the three clippy runs ~0.2 CPU-s together because mbx already replays them, all of `just ts lint` ~4.8 CPU-s.
- **Driver-edit floor**, if kept: a changed driver retranslates all ~92 fixtures, each re-lowering std (~2.3 CPU-s); the harness's steps cannot skip that. Cutting it needs the translator to reuse std's lowering across fixture translations, or fewer fixtures ([ts-consolidate-lang-fixtures](/quest/m0/ts-consolidate-lang-fixtures.md)).

## Waiting

- Maintainer: Drop the `check ts` trims? Measured warm, they would save under 0.5 CPU-s of `just ts lint`'s ~4.8, since mbx already replays the standalone clippy runs and a warm `bun install` takes 20 ms.
  - Drop them (Recommended) - negligible saving, and the stamps would duplicate mbx's replay
  - Implement them - matches the original plan for under 0.5 CPU-s
- Maintainer: Keep a goal for the driver-edit floor (232–258 CPU-s / 23–26 s for a one-line `ts/src` edit, over the original <180 CPU-s / <15 s)?
  - Accept the floor and delete this quest (Recommended) - the remaining cost is per-fixture std lowering, which no harness step can skip; the consolidation quest already owns fewer fixtures
  - Keep it - rewrite this quest to "reuse std's lowering across fixture translations" in `rust2-ts`

## Related

- [Consolidate ts/fixtures/lang/* without regressing #474 isolation](/quest/m0/ts-consolidate-lang-fixtures.md) - fewer fixtures to retranslate after a driver edit
