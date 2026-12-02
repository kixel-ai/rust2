# [L] Support non-unit foreign future outputs in rust2-ffi

## Goal

`rust2-ffi` supports foreign-supplied futures with non-unit `Output` across every binding before `moq` locks v1, covering both unconstrained generic `F::Output` (fixing `moq`'s `clock_timeout` and `clock_timeout_at`) and concrete Rust-inspected `F::Output` values.

Non-goal: exposing Rust's `Poll` or `Context` internals to foreign callers beyond what the binding's async bridge needs.

## Plan

Today `ffi/src/collect.rs` (`foreign_future`) hardcodes foreign futures to `Pin<Box<dyn Future<Output = ()> + Send>>` and refuses any other `Output`. As a result, `moq` currently exports `clock_timeout(duration, Awaitable[None]) -> Awaitable[None]` and `clock_timeout_at(...)`, which cannot wrap `moq`'s own `read_frame() -> Awaitable[Frame | None]` or any value-producing future.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Support both unconstrained generic `F::Output` (as an opaque foreign-owned handle with drop-on-cancel/timeout semantics so Rust passes it through without monomorphization blowup) and concrete Rust-inspected `F::Output` lowered from every binding into Rust on completion (rejected: generic opaque `F::Output` only).
- ✅ Generate a typed C poll callback for each distinct output shape so the compiler checks the result slot. The maintainer rejected a common callback with an erased result pointer. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7353838089)
- ✅ Carry a generic input's value or original exception in its opaque payload. When Rust returns the payload, the binding returns the value or re-raises the exception. Dropping the payload releases it. The maintainer rejected requiring callers to wrap failures as values. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7358384753)

Guidance:

- **Generic unconstrained `F::Output`**: cross the foreign future's result as an opaque foreign-owned payload token with a foreign drop hook, so timeout/cancellation drops a late or cancelled result exactly once matching Rust semantics, and expose generic `timeout<T>(..., Future<T>) -> Future<T>` across bindings.
- **Concrete `F::Output = T`**: lower `T` from each foreign binding into Rust when the foreign future resolves (supporting the exporter's full value/object/record/result types), respecting ownership, cancellation, and panic/error paths across all 9 bindings.
- Prove both generic passthrough (`timeout`/`timeout_at` with success, timeout cancellation, and early drop) and concrete Rust-inspected outputs (`Result`, records, objects, primitives) with differential tests against native Rust in `ffi/fixtures/api` across every binding.

## Waiting

- Maintainer: How should C++ `future::then` deliver a generic input exception after Rust returns its payload? `then(exec, on_value)` has already returned a cancellation handle when the executor runs the poll. The value callback has no argument it can receive for an exception. Blocking `get()`, direct `poll()`, and coroutine `await_resume()` have a caller to rethrow to.
  - Deliver it to an error callback (Recommended) - for a potentially throwing input, `then(exec, on_value, on_error)` calls `on_error(std::exception_ptr)` on the executor. The consumer can rethrow the original exception there. Rust timeout errors still reach `on_value` as the outer Rust `Result`.
  - Rethrow from the posted job - keep `then(exec, on_value)` and let the executor catch the original exception when it runs the job. A worker that lets it escape can terminate the process.

## Closes

- [#1174](https://github.com/kixel-ai/rust2/issues/1174)
