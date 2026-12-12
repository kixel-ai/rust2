# [S] Let pins of a non-Sync value coexist with one thread's local hold

## Goal

`rust2-std`'s base lock (`ffi/std/borrow.rs`) holds a value that is not `Sync` pinned and on one thread at once, so a `Sync` view or a `&mut` child of the value is used beside a thread's `&T` of it, on that thread or another, as Rust allows. A pin conflicts only with an exclusive borrow, a reservation, a move or a drop. Non-goals: changing `Ref::hold`'s walk in `ffi/std/refs.rs` (that is [ffi-disjoint-refmut-threads](/quest/m2/ffi-disjoint-refmut-threads.md)), or any C layout.

## Plan

Decided 2026-12-12 (maintainer, on [kixel-ai/rust2#1645](https://github.com/kixel-ai/rust2/pull/1645)'s second `/quest-advice`): ✅ "refined option 2", fixing the base lock as its own prerequisite PR (rejected: a per-loan thread lock in `lend.rs`, which keeps the pin/`Local` refusals; closing #1645 and keeping main's refusals; keeping #1645's broad `&mut`-loan pin, whose three aliasing races share this cause).

- Count pins in their own word beside `Borrow::state`, which keeps the owner id of a thread's local hold. `local` no longer fails on pins; `pin` fails only on `EXCLUSIVE`, `RESERVED` or `TAKEN`, and waits out `REVOKING`; `take` fails with `Borrowed` while pins remain.
- Store-then-check on both sides, as `list` and `revoke` do: a pin publishes itself as still checking before it reads the state, and `take` marks `REVOKING` before it reads the pins, waiting out any pin still checking, so neither misses the other and a pin that fails never refuses a `take`.
- `borrowed` and `is` read both words.
- Loom: rework `pin_statuses`, `pin_against_local_and_writer` and `pins_share_against_close` in `ffi/tests/borrow.rs`, and add a model of a pin racing a `take`.
- `ffi/tests/refs.rs`'s `not_sync_root_pins_or_holds` flips from `Err(Thread)` to `Ok(7)`: a `Sync` read beside another thread's local hold, which Rust allows.

## Related

- [#1543](https://github.com/kixel-ai/rust2/issues/1543) - the disjoint-halves refusal this unblocks
