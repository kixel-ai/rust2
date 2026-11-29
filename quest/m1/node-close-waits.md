# [S] Node's close of a value that is not Send waits for its home

## Goal

On Node's addon, a JavaScript `close()`, `[Symbol.dispose]()`, or last release of a value that is not `Send` returns only once the value dropped on its home, as a future's `cancel()` already does.
Whatever the value held, such as a loan from another object, is then free when the call returns, as it is on the web, so the next step on the lender succeeds instead of throwing that it is still borrowed or lent.

## Plan

Found by re-reviewing [#1021](https://github.com/kixel-ai/rust2/pull/1021) (Opus `medium`, [#1111](https://github.com/kixel-ai/rust2/pull/1111)): #1021 made `Future::free` (`ffi/runtime/rt/future.rs`) drop a future synchronously on its home when JavaScript frees it, but a value's close and drop still queue the drop through `Dropped::send` (`Object::close` and `Object`'s `Drop` in `ffi/runtime/rt.rs`), and `ffi/README.md`'s Node Threads paragraph promises the wait for futures alone.

- Reproduce first: a protocol or fixture case on Node where JavaScript closes a non-`Send` value holding a loan, then closes or mutably borrows the lender, which passes on the web's module and throws on the addon.
- Recommended: move the `owner.away() && node::from_js()` branch into `Dropped::send`, or a helper all three callers share, and drop the future-only branch, so futures and values wait the same way; then say so in the README.
- The wait costs a round trip to the home per close from JavaScript; the binding benchmark's Node rows measure it.

Public API: none; Node's close of such a value blocks until its drop, as `cancel()` does.
