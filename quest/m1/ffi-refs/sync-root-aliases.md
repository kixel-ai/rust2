# [S] Keep a &T lent from a thread-bound &T of a Sync value's cell on that thread

## Goal

Two `&T`s of one `!Sync` referent are never used on two threads at once, even when every lender they share is `Sync`. Today `rust2-std` lets a `&Cell` and the `&Cell` lent from it race when their value is `Sync`: `c1 = cells(&mut locked)` of a `Mutex<[Cell<u32>; 2]>` (lent from a `Sync` value, so the glue at `ffi/src/glue.rs`'s `new_local` arm makes it stay on its OS thread, tagged `ITSELF`), then `c2 = id(c1)`. The glue computes `send = true` for `c2` from its direct lender's type (`Cell`, not `Sync`), but `Roots::lends` flattens `c1` back to the `Sync` value's loan, which no use holds on one thread. So a home acting as the maker holds `c2` while the maker, under a stand-in id, reads `c1`, or a caller `b` that `c2` was made for uses it while the maker uses `c1`: both run. Non-goals: changing the `std_ref` C layout.

## Plan

Found 2026-12-12 by the oracle test of [kixel-ai/rust2#1645](https://github.com/kixel-ai/rust2/pull/1645) (`ffi/tests/refs/oracle.rs`), which counts these rows as `known_race`: a `Sync` root's `&mut` loan, two `&Cell`s of one cell, one held while the other is used on another thread. They reproduce on `main` before #1645, on its earlier heads, and on its final head. Its two-barrier rows are deterministic: `Row { root: Sync, path: Loan, kinds: [Flat, Cell], at: [0, 0], ctx: (Home, StandIn), .. }` reads `(Ok, Ok)`.

- Fix it in the runtime, not the glue, so every binding's borrows follow it, as `Ref::new_local` already decides a `&T`'s thread.
- Delete `known_race` from `oracle.rs`, so `hold_matches_rust` asserts the rows refused.
- Differential check: the oracle over every row, plus `review_races_stay_refused`'s shape on a `Sync` root.

## Waiting

- Maintainer: how should a `&T` lent from a thread-bound `&T` of a `Sync` value keep to one thread?
  - Carry the tag through `Roots::lends` (Recommended) - a `&T` lent from a `&T` staying on its OS thread itself (`ITSELF`) names that `&T`'s node rather than flattening past it, and `Ref::new_local` makes the new one stay on the same OS thread whatever `send` says. Aliases then share one confinement. Cost: such a `&T` no longer outlives the one it came from once that one's thread exits, which only a node kept past the exit (`keep`) changes.
  - Decide `send` from the flattened lenders - `Ref::new_local` treats `send` as false when any lender it ends up naming, through joins too, is a `Sync` value, so `c2` stays on its OS thread as `c1` does. Cost: a walk of the lenders at each `new_local`, and the same answer as the first option only when the flattened lenders are what made `c1` thread-bound.

## Related

- [#1543](https://github.com/kixel-ai/rust2/issues/1543) - the disjoint-halves change whose oracle found this
