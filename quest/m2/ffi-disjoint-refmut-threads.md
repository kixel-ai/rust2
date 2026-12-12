# [S] Allow disjoint RefMut halves of a non-Sync root across threads

## Goal

Relax ancestor thread pinning in `ffi/std/refs.rs` only across proven disjoint mutable loans so disjoint `RefMut` halves of a `!Sync` root can be used concurrently from different threads without changing `std_ref`'s C layout, while keeping direct root uses and overlapping borrows refused and verified with two-thread tests and the Loom model. Non-goals: making a `!Sync` root itself shareable across threads, or changing `std_ref`'s C ABI layout.

## Plan

Decided 2026-12-08 (maintainer, `/quest-import` on [#1543](https://github.com/kixel-ai/rust2/issues/1543)): ✅ plan in `m2` as a non-ABI runtime fix to eliminate the false refusal in `refs.rs` (rejected: closing as a niche false refusal).

Root cause (from [#1527](https://github.com/kixel-ai/rust2/pull/1527)):

- In `ffi/std/refs.rs`, `Ref::hold` passes `sync = false` for `Use::Shared { sync: false }` all the way up the ancestor walk. When a `Send + !Sync` root (such as `Object<[Cell<u32>; 2]>`) is split into two disjoint `RefMut<Cell<u32>>` halves, a shared use of one half on thread A calls `acquire_local` on the root `Node`, pinning the root to thread A so an exclusive (or shared) use of the disjoint other half on thread B fails with `Status::Thread` before reaching its own node, even though Rust permits both (`&mut Cell<u32>` is `Send`). Similarly, two simultaneous shared uses of disjoint `!Sync` halves split from an intermediate `RefMut<[Cell<u32>; 2]>` collide on that intermediate `Derived` node's `ONE` bit (`Derived::enter`).
- `ffi/tests/refs.rs:546` (`not_sync_halves_hold_beside_each_other`) only covers a `Sync` root (`Object<Mutex<[Cell<u32>; 2]>>`).

Implementation:

- Document the lender invariant and relax ancestor thread pinning (`How::Pin` on `Lender::Value` and `sync = true` on `Lender::Mut`) only when traversing a proven disjoint mutable loan (`LENT_MUT` behind a `Send` `RefMut`), while keeping the root's lifetime/exclusivity checks (`LENT_MUT` entry + `USERS` count), keeping `!Send` halves refused on other threads via their own node's `ITSELF` thread check, and keeping `How::Local` / `ONE` enforcement for direct root uses, aliased shared borrows, and same-element concurrent uses. Keep `Ref` (`std_ref`) and `Derived` C layout unchanged.
- Add actual two-thread positive tests in `ffi/tests/refs.rs` for a `!Sync` root (`[Cell<u32>; 2]`) split into disjoint `RefMut<Cell<u32>>` halves (shared on thread A beside exclusive on thread B, and shared on thread A beside shared on thread B), plus negative controls (direct root use while a half is held, same-half concurrent shared/exclusive use across threads, two aliased shared borrows of the `!Sync` root across threads, and `!Send` halves such as `RefMut<Rc<_>>` staying refused on another thread).
- Extend `ffi/tests/reclaim.rs` (Loom) to cover concurrent cross-thread uses of disjoint halves against root invalidation and direct-use refusal.

## Required

- [Pins beside a local hold](/quest/m1/ffi-refs/pins-beside-local.md) - lets a `RefMut` use pin a `!Sync` root beside a `&T`'s one-thread hold

## Closes

- [#1543](https://github.com/kixel-ai/rust2/issues/1543)
