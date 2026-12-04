# [L] Returned iterators that borrow non-Sync sources shared

## Goal

rust2-ffi exports a returned iterator that keeps a shared borrow of a non-`Sync` source,
or of a `Sync` view a non-`Sync` lender lends, with Rust's laziness, drop order and thread
restrictions intact. [#1282](https://github.com/kixel-ai/rust2/pull/1282) refuses these with a span.

## Plan

The [maintainer decision](https://github.com/kixel-ai/rust2/pull/1282#issuecomment-7399214165)
split these out of #1282, and it supersedes that PR's earlier Go/Dart homing and
eager-callback choices.

- Acquisition, source calls and iterator operations share one route on the actual lender
  chain. It holds from before the factory can run user code until the native iterator
  drops and the last lender guard releases. A `Sync` view doesn't make its non-`Sync`
  lender safe to dispatch independently.
- A caller on another thread must be able to dispatch to that route when its binding moves
  between threads. Reentrant source calls and concurrent acquire and release see the same
  route as the loan.
- Exclusive loans, independently owned values and callback-lent sources keep their current
  behavior, and dispatch returns to normal after the last loan.
- If this routing can't be built without reviving the general homing subsystem, keep the
  refusal.

Cover direct and transitive lenders, thread hops forced in Go and Dart, stored and eager
callbacks, overlapping loans, reentrant factory callbacks, early drop and consuming
collection, all against native Rust.

Decided with the maintainer on 2026-12-04, in /quest-import: ✅ m2, after #1282 (rejected:
m3; keeping the refusal permanently).

## Required

- [Iterator laziness](/quest/m1/ffi-iterator-laziness.md) - the loan analysis this extends

## Closes

- [#1314](https://github.com/kixel-ai/rust2/issues/1314)
