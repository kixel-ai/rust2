# [L] Support non-unit foreign future outputs in rust2-ffi

## Goal

`rust2-ffi` supports foreign-supplied futures with non-unit `Output` across every binding before `moq` locks v1, covering both unconstrained generic `F::Output` (fixing `moq`'s `clock_timeout` and `clock_timeout_at`) and concrete Rust-inspected `F::Output` values.

Non-goal: exposing Rust's `Poll` or `Context` internals to foreign callers beyond what the binding's async bridge needs.

## Plan

Today `ffi/src/collect.rs` (`foreign_future`) hardcodes foreign futures to `Pin<Box<dyn Future<Output = ()> + Send>>` and refuses any other `Output`. As a result, `moq` currently exports `clock_timeout(duration, Awaitable[None]) -> Awaitable[None]` and `clock_timeout_at(...)`, which cannot wrap `moq`'s own `read_frame() -> Awaitable[Frame | None]` or any value-producing future.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Support both unconstrained generic `F::Output` (as an opaque foreign-owned handle with drop-on-cancel/timeout semantics so Rust passes it through without monomorphization blowup) and concrete Rust-inspected `F::Output` lowered from every binding into Rust on completion (rejected: generic opaque `F::Output` only).
- ✅ Generate a typed C poll callback for each distinct output shape so the compiler checks the result slot. The maintainer rejected a common callback with an erased result pointer. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7353838089)

Guidance:

- **Generic unconstrained `F::Output`**: cross the foreign future's result as an opaque foreign-owned payload token with a foreign drop hook, so timeout/cancellation drops a late or cancelled result exactly once matching Rust semantics, and expose generic `timeout<T>(..., Future<T>) -> Future<T>` across bindings.
- **Concrete `F::Output = T`**: lower `T` from each foreign binding into Rust when the foreign future resolves (supporting the exporter's full value/object/record/result types), respecting ownership, cancellation, and panic/error paths across all 9 bindings.
- Prove both generic passthrough (`timeout`/`timeout_at` with success, timeout cancellation, and early drop) and concrete Rust-inspected outputs (`Result`, records, objects, primitives) with differential tests against native Rust in `ffi/fixtures/api` across every binding.

## Waiting

- Maintainer: How should an unconstrained foreign future report an exception to its caller when Rust returns the opaque result? This affects wrapping moq’s own `read_frame()`. Swift exports it as `async throws`, and Python raises the binding’s exception for a Rust `Err`. Today Swift accepts only a nonthrowing closure and Python aborts on an input exception.
  - Carry a returned value or a raised error in the opaque payload (Recommended) - Swift accepts an `async throws -> T` input. When Rust returns the payload, the binding returns its value or raises the original error. Dropping it only releases it. Explicitly unit callbacks keep their existing contract.
  - Carry successful values only - callers must catch failures inside the input and wrap them as values before calling the timeout. Unhandled exceptions keep the binding’s callback failure behavior.

## Closes

- [#1174](https://github.com/kixel-ai/rust2/issues/1174)
