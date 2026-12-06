# [S] Release Dart future state on isolate exit and uncancelable drop

## Goal

Release Dart's `Arc<Foreign>` and `Arc<DartPayload>` halves both when a Dart isolate exits with pending futures given to Rust and when Rust drops an uncancelable `Future<void>` on a live isolate, preventing unbounded Rust-heap leaks across Flutter hot restarts without breaking the `rust2-std` ABI. Non-goal: reclaiming the `Box::leak`'d per-isolate `Home` struct itself.

## Plan

- On `HEAD`, `ffi/runtime/std/dart.rs:780-817` increments `Arc<Foreign>`'s strong count to 2 (`_payloadFuture` in `ffi/src/dart.rs:926-952` does the same for `Arc<DartPayload>`), and `future_done()` / `<space>_payload_done` is the only place dropping Dart's half. When an isolate exits before completion, `Home::exited()` (`dart.rs:261-274`) only drains `home.tasks` and never releases pending futures.
- Bonus live-isolate leak: `_Native.future()` (`ffi/runtime/rt.dart:852-865`) cancels the Dart future in `_drops[token]` without claiming and calling `_dartFutureDone`, so dropping an uncancelable `Future<void>` that never resolves leaks Dart's `Arc<Foreign>` even while the isolate stays alive (match `_payloadFuture`'s claimed-once pattern in `ffi/src/dart.rs:932-938`).
- Track pending foreign futures on `Home` (minimizing contention on the hot path) so `Home::exited()` releases Dart's half cleanly, coordinate with [PR #1447](https://github.com/kixel-ai/rust2/pull/1447) (`ffi-foreign-future-output`), and add Dart tests covering both isolate exit with pending `Future<void>`/`Future<T>` and live-isolate drop of an uncancelable `Future<void>`.

## Closes

- [#1424](https://github.com/kixel-ai/rust2/issues/1424)
