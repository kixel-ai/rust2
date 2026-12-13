# [L] Return ordinary records from synchronous closures in every binding

## Goal

Export a function taking `impl Fn() -> Packet` so a binding can supply a packet synchronously and Rust can use its payload after the closure returns. Cover C, C++, Go, Kotlin, Python, Swift, TypeScript web and Node-API. [The TypeScript byte tests](https://github.com/kixel-ai/rust2/pull/1722#issuecomment-7669861201) currently exercise a promise and the synchronous byte writer separately.

## Plan

- Reproduce the `closure signature` refusal with the API fixture's `Packet { seq, payload: Bytes }`. In `nightly/extract/src/collect.rs`, `closure` admits opaque values through `copied` but excludes ordinary records. Admit owned record results while retaining source diagnostics for unsupported signatures.
- Trace the return through each backend's trampoline and Rust glue. Transfer ownership of nested fields exactly once, keep every buffer alive until Rust takes it, and release partial results on conversion failure. No returned view may depend on callback-local storage.
- Kotlin's `lower_ret` finishes the writer before JNI reads the result. The trampoline uses `Reader::plain`, which has no object references. Carry referenced objects and lent owners through decoding and give Rust an owned result.
- Compare each binding with native Rust using the same synchronous closure fixture. Use the returned record after the callback ends and verify its contents and drops. On web and Node return both copied and lent `std.Bytes`, check pointer identity for a local lend and verify the JavaScript owner stays readable. Exercise Kotlin with a lent payload large enough to cross its lending threshold.
