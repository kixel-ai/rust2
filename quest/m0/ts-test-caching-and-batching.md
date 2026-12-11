# [M] Cache ts fixture steps, drop duplicate tsc, and batch Node differential runs

## Goal

Cut `just ts test` and `check ts` warm CPU and wall time by ~10x (from ~1,650 CPU-s / 108s wall, ~21 CPU-s per warm `lang::*` test, to <180 CPU-s / <15s on edits and <5s when unchanged) and eliminate 600s fixture timeouts on loaded hosts by adding content-addressed `Step` caching, removing duplicate `tsc` passes, reusing a persistent Node worker for differential execution, and trimming redundant `check ts` work while keeping `wasm32-unknown-unknown` as the exact 32-bit differential oracle.

Non-goals: consolidating `ts/fixtures/lang/*` Cargo crates (owned by [ts-consolidate-lang-fixtures](/quest/m0/ts-consolidate-lang-fixtures.md)), switching the native differential oracle to 64-bit host binaries (which diverges from `rust2-ts`'s 32-bit `usize`/`isize` target), or moving `rust2-ts` dependency caching onto `mbx` (owned by [vango-cache/rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)).

## Plan

Local `rusage` measurements showed a single warm `lang::ints` test burns 20.97 CPU-s (20.48s wall), `codec` burns 17.43 CPU-s, and `check ts` burns 25.48 CPU-s. Merge-queue run [48648762191](https://github.com/kixel-ai/rust2/actions/runs/48648762191) burned 2,526.6 test-slot-seconds across 92 `rust2-ts::fixtures` tests even with zero `ts/` changes, and loaded hosts hit nextest's 600s timeout ([#1472](https://github.com/kixel-ai/rust2/issues/1472)).

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Keep `wasm32-unknown-unknown` as the 32-bit differential oracle, add content-addressed `Step` caching, eliminate duplicate `tsc` invocations, and reuse a persistent Node worker across fixtures (rejected: switching pure-math fixtures to host 64-bit native binaries, which breaks exact 32-bit `usize`/`isize` differential equivalence).

Implementation:
- **Content-addressed `Step` caching in `ts/tests/fixtures.rs`:**
  - Share or port `ffi/tests/fixtures/step.rs`'s content-addressed stamp helper so translation (`rust2-ts`), native `wasm32-unknown-unknown` builds, `tsc` type-checking, and Node differential runs replay immediately when their inputs (translator output/binary, fixture sources, runtime files, Node/tsc version) are unchanged.
  - Key downstream `tsc` and Node differential steps strictly on the emitted TypeScript + runtime + `.wasm` bytes rather than the `rust2-ts` binary bytes, so edits that leave a fixture's output unchanged skip `tsc` and Node entirely.
- **Eliminate duplicate `tsc` runs:**
  - `rust2-ts` already runs `tsc` inside `ts/src/check.rs` on every emitted module. In `ts/tests/fixtures.rs`, skip re-running `tsc` when no hand-written caller files were copied into `out`, or pass `--no-typecheck` to the inner `rust2-ts` invocation when `fixtures.rs` immediately runs `tsc` over the emitted output plus hand-written callers (keeping `ts/src/check.rs`'s span-mapping tests like `spans` and `bind` exercising `rust2-ts`'s built-in `tsc` path).
- **Persistent Node differential worker:**
  - Replace 92 separate cold `node --single-threaded tests/differential.ts` process launches with a batched/persistent Node worker (or pooled worker per nextest process / grouped fixture test) that loads each fixture's `.wasm` + translated ES module and runs all cases without paying V8 startup + `differential.ts` parse cost per fixture.
- **Trim `check ts` (`ts/justfile`):**
  - Skip `bun install --frozen-lockfile --ignore-scripts --filter @moq/net` in `ts/justfile` when `.work/moq/node_modules` already carries a stamp matching `.work/moq/bun.lock`.
  - Under `just ci`, avoid running `cargo clippy` on standalone workspaces `fixtures/model`, `fixtures/bindgen`, and `fixtures/encoder` when neither their sources/manifests nor the nightly toolchain changed (keeping `--all` / `just ts check` full).
- **Verify:** record before/after `just ts test` and `check ts` CPU-s and wall time (warm unchanged, single-file `ts/src/` edit, and cold), and confirm full differential parity across every fixture.

## Closes

- [#1472](https://github.com/kixel-ai/rust2/issues/1472)

## Related

- [Consolidate ts/fixtures/lang/* without regressing #474 isolation](/quest/m0/ts-consolidate-lang-fixtures.md) - collapses the 74 `lang/*` Cargo crates that drive inner-cargo lock contention
- [Warm foreign compiler daemons and cross-worktree action CAS in vangod](/quest/m1/vango/foreign-actions.md) - upgrades local `Step` stamps into fleet-wide cross-worktree CAS
