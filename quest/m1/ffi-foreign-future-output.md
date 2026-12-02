# [L] Support non-unit foreign future outputs in rust2-ffi

## Goal

`rust2-ffi` supports foreign-supplied futures with non-unit `Output` across every binding before `moq` locks v1, covering both unconstrained generic `F::Output` (fixing `moq`'s `clock_timeout` and `clock_timeout_at`) and concrete Rust-inspected `F::Output` values.

Non-goal: exposing Rust's `Poll` or `Context` internals to foreign callers beyond what the binding's async bridge needs.

## Plan

Today `ffi/src/collect.rs` (`foreign_future`) hardcodes foreign futures to `Pin<Box<dyn Future<Output = ()> + Send>>` and refuses any other `Output`. As a result, `moq` currently exports `clock_timeout(duration, Awaitable[None]) -> Awaitable[None]` and `clock_timeout_at(...)`, which cannot wrap `moq`'s own `read_frame() -> Awaitable[Frame | None]` or any value-producing future.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Support both unconstrained generic `F::Output` (as an opaque foreign-owned handle with drop-on-cancel/timeout semantics so Rust passes it through without monomorphization blowup) and concrete Rust-inspected `F::Output` lowered from every binding into Rust on completion (rejected: generic opaque `F::Output` only).

Guidance:

- **Generic unconstrained `F::Output`**: cross the foreign future's result as an opaque foreign-owned payload token with a foreign drop hook, so timeout/cancellation drops a late or cancelled result exactly once matching Rust semantics, and expose generic `timeout<T>(..., Future<T>) -> Future<T>` across bindings.
- **Concrete `F::Output = T`**: lower `T` from each foreign binding into Rust when the foreign future resolves (supporting the exporter's full value/object/record/result types), respecting ownership, cancellation, and panic/error paths across all 9 bindings.
- Prove both generic passthrough (`timeout`/`timeout_at` with success, timeout cancellation, and early drop) and concrete Rust-inspected outputs (`Result`, records, objects, primitives) with differential tests against native Rust in `ffi/fixtures/api` across every binding.

## Waiting

- Maintainer: How should a C caller supply a non-unit future's result? The current poll callback returns only a readiness bit. Both choices can keep that callback for explicitly unit futures. Existing generic timeout callers need regenerated bindings because the timeout's success now carries a value.
  - Generate a typed poll callback per distinct output shape (Recommended) - the C compiler checks the result slot, including an opaque token for unconstrained output and the concrete representation for a Rust-inspected output.
  - Use a shared poll callback with an erased result pointer - fewer header types, but a caller that writes the wrong result layout can compile and corrupt memory.

## Closes

- [#1174](https://github.com/kixel-ai/rust2/issues/1174)
