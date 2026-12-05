# [L] Support non-unit foreign future outputs in rust2-ffi

## Goal

`rust2-ffi` supports foreign-supplied futures with non-unit `Output` across every binding before `moq` locks v1, covering both unconstrained generic `F::Output` (fixing `moq`'s `clock_timeout` and `clock_timeout_at`) and concrete Rust-inspected `F::Output` values.

C and C++ already carry an unconstrained generic `F::Output` as a payload ([#1239](https://github.com/kixel-ai/rust2/pull/1239)). The other seven bindings (Python, Kotlin, Swift, Go, Dart, C#, and TypeScript on web, Node, and React Native) still pass a future of nothing through `<prefix>_payload_future_of` and get nothing back, and no binding lowers a concrete `F::Output`.

Non-goal: exposing Rust's `Poll` or `Context` internals to foreign callers beyond what the binding's async bridge needs.

## Plan

`ffi/extract/src/collect.rs` offers a foreign future of an unconstrained `F::Output` as `Pin<Box<dyn Future<Output = Box<dyn Any + Send + Sync>> + Send>>`. The IR's `Type::PayloadFuture` and `Type::Payload` carry it, and the C ABI's `<prefix>_payload_future` writes a `<prefix>_payload` of foreign data and its release function, which Rust holds as `rt::Kept` and hands back. A concrete `F::Output` other than `()` is still refused.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Support both unconstrained generic `F::Output` (as an opaque foreign-owned handle with drop-on-cancel/timeout semantics so Rust passes it through without monomorphization blowup) and concrete Rust-inspected `F::Output` lowered from every binding into Rust on completion (rejected: generic opaque `F::Output` only).
- ✅ Generate a typed C poll callback for each distinct output shape so the compiler checks the result slot. The maintainer rejected a common callback with an erased result pointer. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7353838089)
- ✅ Carry a generic input's value or original exception in its opaque payload. When Rust returns the payload, the binding returns the value or re-raises the exception. Dropping the payload releases it. The maintainer rejected requiring callers to wrap failures as values. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7358384753)
- ✅ For a potentially throwing input, C++ `future::then(exec, on_value, on_error)` delivers a generic input exception to `on_error(std::exception_ptr)` on the executor. Rust timeout errors still reach `on_value` as the outer Rust `Result`. The maintainer rejected rethrowing from the posted job. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7381013520)
- ✅ Land the generic payload ABI with C and C++ first, fully generic and with `on_error` proven, while the other seven bindings pass an empty payload and keep their surfaces; this quest then covers their remaining work. The maintainer rejected landing all nine bindings in one PR. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7385944753)
- ✅ Offer the payload only for an output the bounds leave free, which no other parameter or bound names; refuse a bound equating two futures' outputs, and one fixing an output as `Box<dyn Any + Send + Sync>`, with a source span. Count a binding's own future input as throwing, and tag `<prefix>_payload` with its producer so a binding checks it before reading the data. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7390525508)
- ✅ Refuse a concrete `Pin<Box<dyn Future<Output = Box<dyn Any + Send + Sync>> + Send>>` parameter with a source span, read a bound on `<F as IntoFuture>::IntoFuture` as part of `F`, and have a returned C++ future check its payload against the tag of the module that made the call. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7394177022)
- ✅ Pass a moved-from C++ payload future's null handle to Rust's own null-future abort, check a payload's stored exception in every build and abort where it cannot be rethrown, and allocate the tag wrapper before the Rust call. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7394804931)

Guidance:

- **Generic `F::Output` in the other seven bindings**: give each a generic signature, such as `within<T>(..., Awaitable[T]) -> Awaitable[T]`, that boxes its own value or exception in the payload under its own tag, checks the tag of one handed back, and returns its value or re-raises its exception. Retire `<prefix>_payload_future_of` once no binding passes an empty payload. Prove each with the differential `fixtures/api/examples/payloads.rs` that C++'s `payloads` case already matches.
- **Concrete `F::Output = T`**: lower `T` from each foreign binding into Rust when the foreign future resolves (supporting the exporter's full value/object/record/result types), respecting ownership, cancellation, and panic/error paths across all nine bindings, with a typed poll callback per output shape.
- Prove concrete Rust-inspected outputs (`Result`, records, objects, primitives) with differential tests against native Rust in `ffi/fixtures/api` across every binding.

## Closes

- [#1174](https://github.com/kixel-ai/rust2/issues/1174)
