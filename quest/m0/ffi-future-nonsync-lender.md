# [S] Hold !Sync lenders exclusively when a future borrows a lent Sync view

## Goal

`Object::borrow_arc` in `ffi/runtime/std/lib.rs` holds every `!Sync` lender in a lent `Sync` view's lender chain exclusively for the future's lifetime (matching [ffi/README.md](/ffi/README.md)), preventing cross-thread polling or cancellation from releasing or sharing a `!Sync` lender off its acquisition thread.

## Plan

Culprit PR: [kixel-ai/rust2#678](https://github.com/kixel-ai/rust2/pull/678) (introduced `lender_local` without upgrading `Object::borrow_arc` to hold `!Sync` lenders exclusively; uncovered during [kixel-ai/rust2#1282](https://github.com/kixel-ai/rust2/pull/1282)).

Today `Object::borrow_arc` calls `object.shared()`, which walks `Lender` using `Lends::hold(..., local = true)` for `!Sync` lenders. Because `local` acquires a thread-bound shared borrow on the acquisition thread, polling or cancelling the resulting future on another thread violates `Object`'s thread-affinity invariant and leaves the `!Sync` lender open to concurrent shared calls or wrong-thread release.

- Update `Lends` and `Object::borrow_arc` in `ffi/runtime/std/lib.rs` so futures acquire an exclusive borrow on every `!Sync` lender along the chain and release it cleanly on completion or cancellation from any thread.
- Bump `rust2-std`'s patch version in `ffi/runtime/std/Cargo.toml` (keeping ABI 1) so main publishes the fix on landing.
- Add a regression test in `ffi/runtime/std` (and `ffi/tests`) that lends a `Sync` view through a `!Sync` lender chain, starts a future borrowing that view, verifies exclusive access until completion/cancellation, and polls and cancels it from separate threads.
