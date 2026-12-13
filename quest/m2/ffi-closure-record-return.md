# [L] Return ordinary records from synchronous closures in every binding

## Goal

Export a function taking `impl Fn() -> Packet` so a binding can supply a packet synchronously and Rust can use its payload after the closure returns. Cover C, C++, Go, Kotlin, Python, Swift, TypeScript web and Node-API. [The TypeScript byte tests](https://github.com/kixel-ai/rust2/pull/1722#issuecomment-7669861201) currently exercise a promise and the synchronous byte writer separately.

## Plan

- Reproduce the `closure signature` refusal with `Packet`. Admit an owned ordinary record, optionally inside one `Option`, with the existing optional `Result<_, String>` wrapper for lent and kept closures alike. Apply the foreign future output checks to that value. A `Send` record can hold owned collections, paths and copyable handles. Refuse thread-bound records and unsupported signatures with a source span.
- Lend a fresh `rt::Slot<T>` to each invocation. Share slot names and the checked `slot_set` and `slot_fail` parameter conversions with foreign futures, emitting a future struct only where used. Keep direct returns for scalars, strings and opaque values.
- Kotlin calls the setter inside its dispatcher while the writer keeps references alive. Preserve JNI unwinding for invalid values and abort on failed setter checks.
- Compare all eight bindings with native Rust after the callback returns, including nested heap fields, a failure partway through conversion and exact drops. Verify local lend identity, copied bytes and continued owner access on web and Node, and exercise a large Kotlin lend.
