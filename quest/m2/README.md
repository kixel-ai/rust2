# m2: research

## Goal

Research work with a named consumer that is not waiting on it yet: rust2-wasm, moq's
browser route, the TypeScript translator that has to beat it, [rust2-lean](/driver/lean/README.md),
MIR-to-Lean 4 extraction for `moq` and `kixel-ai/kio` (not gated on the browser WASM gate),
and the build-CPU research epics [mir-vm](/quest/m2/mir-vm/README.md) (direct MIR VM, safe no-borrowck tier, and hybrid native/JIT spike for [vango](/quest/m1/vango/README.md), promoted to `m1`)
and [rust-lite](/quest/m2/rust-lite/README.md) (dev-erased primitives, zero-`syn` reflection, and
boundary linting). crabx's quests moved
to [kixel-ai/crabx](https://github.com/kixel-ai/crabx).

## Plan

Decided with the maintainer on 2026-10-23: the translator measures before it
builds. The benchmark and census come first; each spike's report rescopes or
deletes the quests that follow it.

Decided with the maintainer on 2026-10-24: the translator's output ranks correctness,
then speed, then the size of the consumer's final tree-shaken, minified JS; readability
is not a goal, and types must be solid at the API boundary ([design](/ts/README.md#design)).

Decided with the maintainer on 2026-11-09, in the quest audit: WASM ships, and the
translator must beat it. [rust2-wasm](/quest/m2/wasm/README.md) is the browser route and
holds the gate; until it reports, translator work is only what the gate needs.

Decided with the maintainer on 2026-11-12, in the quest audit:

- ✅ The translator gets a performance pass before the gate judges it:
  multi-byte encodes (now written in place) and
  iterator adaptors (fused per chain in [#779](https://github.com/kixel-ai/rust2/pull/779)), which
  [the supporting binding-benchmark port](/quest/m3/ts-model/routes.md) (moved out of the
  gate on 2026-12-07) originally required, and
  [the per-call crossing report](https://github.com/kixel-ai/rust2/pull/760), which finds
  no clear varint lead in Chrome but a remaining lead on frames and async. On the 2026-11-12 nightly
  ([run 43246857664](https://github.com/kixel-ai/rust2/actions/runs/43246857664), Chromium)
  the translation ran about 5 times wasm's time on compute, geometric mean over 82 rows.
  Rejected: the spike alone, with fixes frozen behind the gate; judging the translator as
  it stands.
- ✅ [The model epic](/quest/m3/ts-model/README.md) moves to m3 with a `Required` on the
  gate, since once [#722](https://github.com/kixel-ai/rust2/pull/722) merges its only
  content is a wait on moq, which m3 holds (moved to `m3` on 2026-12-07). Rejected: keeping
  it in m2.

Decided with the maintainer on 2026-10-26: the translator targets browsers. A native
runtime such as Node or Bun calls Rust through [rust2-ffi](/ffi/README.md), so Node and
Bun matter only as proxies for V8 and JavaScriptCore, and a speed call that splits them
from the browsers goes to the browsers.

The fork's feature quests folded into the [exporter](/ffi/README.md);
[m1](/quest/m1/README.md#plan) records why.

Decided with the maintainer on 2026-11-18, in the per-language audit: ✅ the translator
gets a second performance pass before the gate, all of it,
slice scalarization included. Rejected: only the cheap levers before the gate; all of it
after the gate. Its testing finds, [fuzzing](/quest/m3/ts-fuzz.md) and
[random MIR programs](/quest/m3/ts-rustlantis.md), wait in m3 under the gate rule; better
source maps were dropped, since debugging ranks below speed and size.

Decided with the maintainer on 2026-12-03 (`/quest-plan` in `rust2`): ✅ [prebuilt `rust2-ts` releases and shared driver packaging](/quest/m2/ts-release/README.md) join m2 regardless of [the gate](/quest/m2/wasm/README.md), overriding the gate rule for this release and ergonomic packaging work only. WASM remains moq's browser route, `rust2-ts` stays a 0.x experiment with no promise of stable output, and non-release translator features still wait in m3 behind the gate. Rejected: waiting for the gate; docs-only `nix run`; dropping it.

Decided with the maintainer on 2026-12-04 (`/quest-plan` in `rust2`): ✅ [simplify `rust2-ts` into a pure safe-Rust DOM and Web-API translator](/quest/m1/ts-simplify/README.md) (promoted to m1 the same day as an explicit exception to the 2026-11-09 gate rule so `moq` can evaluate and adopt the simplified `rust2-ts` DOM/orchestration surface first over `@rust2/std`, while `rust2-wasm` remains `moq`'s browser route for compute/`unsafe` crates and the gate baseline) gates [prebuilt `rust2-ts` releases](/quest/m2/ts-release/README.md) until simplification lands. Delete CPU micro-opt passes (`fuse`/`scalar`/`encode`/`inline`), raw-pointer-deref/copy-fixpoint whack-a-mole, and unused exotic `std` mirrors (retaining safe `SmallVec`, `HashTable`, `BinaryHeap`, `as_chunks_mut`, `static`, `slice::from_mut`, and `ptr::eq`); keep a fast internal value/box model (with recursive deep copy of nested `Copy` aggregates) and `@rust2/std` `Ref<T>`/`RefMut<T>` only at crate boundaries; keep `rust2-ts` and `rust2-wasm` as separate binaries with no automatic WASM fallback; and reframe [the WASM gate](/quest/m2/wasm/README.md) around DOM/WebTransport/WebCodecs/WebGPU boundary pipelines instead of integer parsing. This supersedes the 2026-11-12 and 2026-11-18 pre-gate CPU performance-pass decisions above, rules 3 and 5 of [m3's unsafe policy](/quest/m3/README.md) (keeping rule 2 for safe wrappers over `std` and common crates), and the `unsafe`-pointer runtime-check exception in [AGENTS.md](/AGENTS.md) for `rust2-ts` (rejected: keeping `ts-release` running in parallel; keeping existing pointer-deref/optimizer passes; adding a `--wasm` fallback inside `rust2-ts`).

Decided with the maintainer on 2026-12-04 (`/quest-plan` in `rust2`): ✅ scaling `kla` for 100M-state CPU model checking joined m2 behind kla hardening ([kixel-ai/rust2#1364](https://github.com/kixel-ai/rust2/pull/1364)) so `moq`'s largest TLA+ configs (`SubscribeAccounting`, `SubscribeDedupThree`) can retire onto `kla`: parentless safety BFS with depth-bounded replay, opt-in level-synchronous multi-threaded safety/find BFS (`.parallel()` / `.threads(n)`, default 1 thread, `Send + Sync` only on parallel) over a compact concurrent 128-bit fingerprint set with deterministic violations via serial depth-bounded replay, and `.canonical(|s| ...)` symmetry canonicalization, both rejecting `.live()` at compile time via type state (rejected: single-threaded safety memory only; adding a `no_std + Copy` GPU spike; multi-threaded by default; parallelizing `live()`; `Explore::canonical` with runtime refusal; dropping).
