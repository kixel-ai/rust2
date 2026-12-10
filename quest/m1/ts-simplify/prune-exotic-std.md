# [M] Prune exotic std mirrors and dead alloc code from rust2-ts

## Goal

Prune unused exotic `std` mirrors (`LinkedList`, `Location::caller` source-path parsing, unused `rs/hook.ts`/`rs/location.ts`) and dead `std::alloc` runtime code (`ts/runtime/rs/alloc.ts:108-224`) from `ts/src/lower/` and `ts/runtime/` before the 2026-12-24 nightly bump, while preserving every safe `std`/ecosystem mirror `moq` and fixtures depend on (`Layout`/`TryReserveError`, `smallvec`, `hashbrown::HashTable`, `BinaryHeap`, `LONE`/`sliceOfPlace`), and remove stale copy-fixpoint docs in `ts/README.md`.

Non-goals: deleting `Layout`, `TryReserveError`, `CAPACITY_OVERFLOW`, or `allocError` in `ts/runtime/rs/alloc.ts:13-106` (actively imported by `rs.ts:17`, `collections.ts:19`, and `str.ts:42`), removing `smallvec`/`HashTable`/`BinaryHeap`, or rewiring `@rust2/std` public boundaries (owned by [prune-std-and-boundary-ref](/quest/m1/ts-simplify/prune-std-and-boundary-ref.md)).

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ split exotic-`std` pruning from `@rust2/std` boundary wiring so it lands unblocked before [nightly-bump](/quest/m0/nightly-bump.md) (`2026-12-24`) cuts the 6-week nightly diff tax.

- Delete `LinkedList` lowering and runtime, `Location::caller` source-path parsing, and unused `rs/hook.ts`/`rs/location.ts`, refusing removed items loudly at their source spans.
- Delete only the dead `std::alloc` section of `ts/runtime/rs/alloc.ts:108-224` (`Block`, `alloc`, `allocAs`, `allocBytes`, `dealloc`, `realloc`, `handleAllocError`), keeping or relocating `Layout`, `TryReserveError`, `CAPACITY_OVERFLOW`, and `allocError` (`ts/runtime/rs/alloc.ts:13-106`) used by `try_reserve`.
- Clean up stale whole-crate copy-fixpoint prose in `ts/README.md:25-26,1306-1309` left behind after `cut-opts-and-unsafe` removed `copy.rs`'s fixpoint.
- Verify all `ts` differential tests and snapshot suites stay green.
