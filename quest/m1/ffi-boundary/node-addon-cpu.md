# [L] Remove native Node addon per-call CPU regressions

## Goal

Repeat baselines, then find and remove the native Node addon's per-call object, finalizer, and wake costs so streaming and compound calls at least match the previous addon without relaxing safety.

Non-goals: reverting to the Web-cloned Node addon (`rt.node.ts` / `rust2-wasm`) or directing Node callers to the Web build; measurement-only work without landing the fixes; relaxing any binding safety check (borrow exclusivity, use-after-move/close, thread checks, cross-addon isolation, check-once wrapper validation, abort on Rust panic, or no silent fallbacks); exposing raw native memory to V8; regressing peak memory behavior during long synchronous loops (~2.13 GiB RSS in [bench/ffi/README.md](/bench/ffi/README.md)); changing public TypeScript ergonomics (covered by [ts-ergonomics](/quest/m2/ffi-ergonomics/ts-ergonomics.md)); or changing nested `Result` union layout (covered by [nested-result](/quest/m1/ffi-boundary/nested-result.md)).

## Plan

Decided 2026-12-21 (maintainer, `/quest-import` in `rust2`):
- ✅ **Repeat baselines and optimize the native Node addon to at least match the previous addon on streaming and compound calls while keeping safety rules unchanged** (rejected: measurement-only quest; accepting the CPU regression or directing Node callers to the Web build).

Culprit PR: [kixel-ai/rust2#2071](https://github.com/kixel-ai/rust2/pull/2071) (`b79c423f7`, direct native Node-API binding), which retired `node-native-api.md` and left single-run CPU regressions in [bench/ffi/README.md](/bench/ffi/README.md) (lines 1522–1572, `azure-x64`, Node 24.22.3, MoQ `ad55afde`) against the previous `main` addon (`656f17aab`):
- Ready read (`write and ready read`): 3,055 -> 7,558 CPU ns (2.5x)
- Woken read (`write and woken read`): 10,044 -> 38,616 CPU ns (3.8x; Web build in Node is 8,692 CPU ns, ~4.4x faster)
- Handoff (`reader and writer handoff`): 11,560 -> 41,291 CPU ns (3.6x)
- `track.info()`, clone and dispose: 710 -> 6,036 CPU ns (~8.5x)
- `frame, 16 B copy`: 673 -> 5,997 CPU ns (~9x; direct field rows time a full frame round-trip vs lent source on previous main/Web, while streaming rows compare the same end-to-end operation)
- Also regressed: `track.largest()` (336 -> 818 ns), `write, reused timestamp` (734 -> 1,450 ns), `write, fresh timestamp` (938 -> 2,588 ns), and `read one byte from existing payload` (29.8 -> 107 ns). Leaf calls improved (`track.is_closed()` 250 -> 198 ns; `demand.start()` 231 -> 163 ns) and peak RSS fell to ~2.13 GiB (`bench/ffi/README.md:1591-1620`), which must be preserved.

### 1. Repeat paired baselines and profile first

- The current table in `bench/ffi/README.md:1522-1572` has one run per column in fixed-order loops that share a process, mixing GC pauses with per-call conversion cost.
- Freeze a repeatable harness (`RUST2_COUNT_LANGS="ts-node ts-addon"` via `quest gate`, plus `GNU time` peak RSS and the synchronous disposal loop in `bench/ffi/README.md:1606-1620`) and run at least 5 alternating A/B trials comparing current `main` against pre-#2071 `656f17aab` (with its one caller type-check fix noted in `bench/ffi/README.md:1533-1536`) and Web-in-Node, reporting median and range.
- Profile CPU time (`perf`, Node `--cpu-prof`, and isolated microbenchmarks) to attribute actual limiters before optimizing rather than guessing from source.

### 2. Profile-guided optimization targets (preserving safety and memory)

Run a hillclimb loop testing one grounded hypothesis at a time against the frozen harness, keeping only wins past noise that keep regression tests green and peak RSS bounded (~2.13 GiB ceiling and flat synchronous-disposal memory):
- **Per-call `Cx` and handle wrap/disposal churn (`ffi/node/runtime/rt.rs:1185-1197`, `:1677-1725`, `:1855-1884`, `:3165-3180`):** avoid heap-allocating `Box<dyn Any>` keepers on every borrowed handle, `Box<u8>` wrapper keys, `HashMap` lookups, `napi_remove_wrap`, and JS `WeakSet.add`/`has` calls on every handle creation and disposal without reintroducing Node's deferred-finalizer RSS growth.
- **Opaque `Copy` values and `RefBox` / `Copies` table (`ffi/node/runtime/rt.rs:1080-1109`, `:1739-1763`, `:2317-2441`):** eliminate per-call `Box<dyn Any>` + weak `napi_ref` + `napi_wrap` + `napi_get_reference_value` + `napi_strict_equals` checks on opaque `Copy` values (`Timestamp`, `ClockInstant`, `TrackPosition`) and non-owning `Ref` nodes, and remove multi-object + `BigInt` + JS `refMake`/`refRead` round-trips on `track.info()` and `Ref` borrows while keeping cross-addon forgery impossible.
- **Pending futures, wakes, and relay dispatch (`ffi/node/runtime/rt.rs:462-465`, `:684-696`, `:2977-3098`, `ffi/node/src/functions.rs:514-540`):**
  - Profile the ~2x CPU-over-wall gap on woken reads (38,616 CPU / 20,622 wall ns) and handoffs (41,291 CPU / 22,354 wall ns): `Pending::step` inserts a `Token::Wake` into `Local::tokens`, making `Home::relays()` (`tokens.len()`) non-zero so subsequent non-`direct` calls (including `writeFrame`) detour through `Home::serve_relays` onto a worker thread while the JS thread spins. Verify whether wake-only tokens (which only schedule microtasks and never run synchronous JS callbacks) can be tracked apart from reentrant callback/closure/reader tokens without breaking active-waiter, cross-thread, or teardown semantics (`ffi/tests/node.ts`).
  - Cut per-pending-call overhead in `Cx::pending` (two `napi_create_function` allocations for `cancel`/`resume`, three `Root` refs, `Rc<Pending>`, `HashMap` insert, JS `std.registerCall` closures/`WeakMap`s, and per-poll `Token::Wake` `Entry`/`Root` allocation) and inspect ready-read overhead (`cx.ready` -> `std.ready` + `std.Ok` + record construction).
- **`Bytes` crossings and payload byte access (`ffi/node/runtime/rt.rs:2061-2127`):** reduce JS/native round-trips in `bytes()`, `return_bytes()` (`Rc<Bytes>` + `Box<u8>` + `napi_wrap` finalizer + `adjust_external_memory` + JS `bytesFromLender`/`bytesFromCopy`), boxed `Release` drops calling `bytesRelease`, and `lender.at` (`payload.at(0)` currently 107 ns vs 29.8 ns). Use [bench/ffi/node-policies.sh](/bench/ffi/node-policies.sh) if re-testing copy/loan thresholds or property-key strategies, keeping the shipped addon free of policy switches.
- **Generated glue overhead (`ffi/node/src/{lib.rs,convert.rs,functions.rs}`):** if profiling shows C-ABI shim marshalling or `@rust2/std` internal hook boundaries remain a top limiter after runtime fixes, simplify them in place (keeping `rust2-wasm` Web behavior and public `.d.ts` intact, and bumping `@rust2/std` version/ABI checks per `CONTRIBUTING.md` if internal `@rust2/std` helpers change).

### 3. Verification

- Keep every binding safety invariant intact: borrow exclusivity, use-after-move/close, thread checks, cross-addon isolation, check-once wrapper validation (`Str`, `Char`, `NonZero`, `Bytes`, `StaticStr`, `StaticBytes`), `Call.cancel()`/`withSignal()` and `cancelSibling`, and worker teardown.
- Run differential, surface, package, protocol, and shapes tests across Node, Bun, and Deno as supported (`api_node`, `api_node_package`, `api_node_protocol`, `shapes` `node` round-trip, `just ffi moq-node`, `api_surface`, `just ffi moq-c --check-surface`, `ffi/tests/abi.rs`, and `just ci`).
- Record final repeated paired A/B benchmark results (median and range across >= 5 trials for streaming and compound calls, plus peak RSS and synchronous-disposal loop RSS) in `bench/ffi/README.md`, confirming streaming and compound calls at least match the previous addon without regressing leaf calls or memory.

## Closes

- [#2084](https://github.com/kixel-ai/rust2/issues/2084)

## Related

- [Fix C++, Swift, and Go hot-path allocations, cgo crossings, and Swift @inlinable bloat](/quest/m1/ffi-boundary/systems-bindings-perf.md) - sibling binding runtime performance quest
- [Represent nested Result with one active union arm](/quest/m1/ffi-boundary/nested-result.md) - touches `ffi/node` `Result` lowering
- [Delete the legacy lending forms and give C's twins their plain names](/quest/m1/ffi-refs/remove-legacy-lender.md) - touches `ffi/std` and binding runtimes
- [TypeScript ergonomics: Rank-2 ScopedRef, literal smart constructors, Result/?, scopedAsync, and std.match](/quest/m2/ffi-ergonomics/ts-ergonomics.md) - additive TypeScript/Node surface ergonomics
