# [M] Cache ts fixture steps and trim redundant ts check work

## Goal

Cut `just ts test` and `check ts` warm CPU and wall time (from ~1,650 CPU-s / 108s wall, ~21 CPU-s per warm `lang::*` test, to <180 CPU-s / <15s on narrow edits and <5s when unchanged) and eliminate 600s fixture timeouts on loaded hosts by adding sound content-addressed `Step` caching in `ts/tests/fixtures.rs` and trimming redundant `check ts` work, while keeping `wasm32-unknown-unknown` as the exact 32-bit differential oracle and preserving both unused-local and binding-signature TypeScript checks.

Non-goals: consolidating `ts/fixtures/lang/*` Cargo crates (owned by [ts-consolidate-lang-fixtures](/quest/m0/ts-consolidate-lang-fixtures.md)), building a cross-process Node daemon ahead of `vangod` (owned by [vango/foreign-actions](/quest/m1/vango/foreign-actions.md)), switching the native differential oracle to 64-bit host binaries (which diverges from `rust2-ts`'s 32-bit `usize`/`isize` target), or moving `rust2-ts` dependency caching onto `mbx` (owned by [vango-cache/rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)).

## Plan

Local `rusage` measurements showed a single warm `lang::ints` test burns 20.97 CPU-s (20.48s wall), `codec` burns 17.43 CPU-s, and `check ts` burns 25.48 CPU-s. Merge-queue run [48648762191](https://github.com/kixel-ai/rust2/actions/runs/48648762191) burned 2,526.6 test-slot-seconds across 92 `rust2-ts::fixtures` tests even with zero `ts/` changes, and loaded hosts hit nextest's 600s timeout ([#1472](https://github.com/kixel-ai/rust2/issues/1472)).

Decided 2026-12-10 (maintainer `/quest-plan`, tightened in PR review):
- ✅ Keep `wasm32-unknown-unknown` as the 32-bit differential oracle and add sound content-addressed `Step` caching over the complete harness inputs (rejected: switching pure-math fixtures to host 64-bit native binaries, which breaks exact 32-bit `usize`/`isize` differential equivalence; building a cross-process Node daemon across nextest worker processes, which adds lifecycle/stale-state machinery for a small startup share before `vangod` handles warm workers; dropping either `tsc` check unsafely without preserving both `noUnusedLocals`/`noUnusedParameters` and `ts/src/check.rs`'s binding check module).

Implementation:
- **Sound content-addressed `Step` caching in `ts/tests/fixtures.rs`:**
  - Share or port `ffi/tests/fixtures/step.rs`'s content-addressed stamp helper so translation (`rust2-ts`), native `wasm32-unknown-unknown` builds, outer `tsc` type-checking, and Node differential runs replay immediately when all of their inputs are unchanged.
  - Key each downstream `tsc` and Node differential `Step` on **every** input it reads (excluding `CARGO_BIN_EXE_rust2-ts` bytes from steps that do not run the translator): emitted TypeScript, `ts/runtime/`, `tsconfig.json`, hand-written caller files, `ts/tests/differential.ts`, `ts/tests/inputs.ts` and every imported harness script, CLI arguments, case count, `.wasm` bytes, optional `wasm-bindgen` JS glue, and Node/`tsc` version. An edit to `ts/tests/inputs.ts` or any harness script must always invalidate and rerun the differential step.
- **Preserve both TypeScript check semantics:**
  - `ts/src/check.rs` checks the temporary binding check module (deleted afterwards) without `noUnusedLocals`/`noUnusedParameters`, while `ts/tests/fixtures.rs:371-389` checks with `noUnusedLocals`/`noUnusedParameters` plus hand-written callers. Keep both semantics intact: rely on content-keyed `Step` replay for the outer `tsc` pass (or combine both into a single invocation only if both the binding check module and the stricter unused-name settings run together, without adding a user-facing `--no-typecheck` flag).
- **Intra-process Node reuse only where natural:**
  - Measure Node startup's actual share of a single `lang::*` test; keep one `node --single-threaded` invocation per nextest test process behind `Step` replay (no cross-process daemon), and reuse a single Node invocation inside any multi-module grouped fixture test created by [ts-consolidate-lang-fixtures](/quest/m0/ts-consolidate-lang-fixtures.md).
- **Trim `check ts` (`ts/justfile`):**
  - Skip `bun install --frozen-lockfile --ignore-scripts --filter @moq/net` in `ts/justfile` when `.work/moq/node_modules` already carries a stamp matching `.work/moq/bun.lock`.
  - Under `just ci`, avoid running `cargo clippy` on standalone workspaces `fixtures/model`, `fixtures/bindgen`, and `fixtures/encoder` when neither their sources/manifests/lockfiles nor the nightly toolchain changed (keeping `--all` / `just ts check` full).
- **Verify:** record before/after `just ts test` and `check ts` CPU-s and wall time (warm unchanged, single-file `ts/src/` edit, `ts/tests/inputs.ts` edit confirming invalidation, and cold), and confirm full differential parity across every fixture.

## Closes

- [#1472](https://github.com/kixel-ai/rust2/issues/1472)

## Related

- [Consolidate ts/fixtures/lang/* without regressing #474 isolation](/quest/m0/ts-consolidate-lang-fixtures.md) - collapses the 74 `lang/*` Cargo crates that drive inner-cargo lock contention
- [Warm foreign compiler daemons and cross-worktree action CAS in vangod](/quest/m1/vango/foreign-actions.md) - upgrades local `Step` stamps into fleet-wide cross-worktree CAS and warm workers
