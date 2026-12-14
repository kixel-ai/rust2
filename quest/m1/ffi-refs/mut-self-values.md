# [S] Export async, Result, and JNI &mut self methods on values through RefMut

## Goal

Export `async`, `Result`-returning, and JNI `&mut self` methods on records, enums, and opaque values through `RefMut<T>` in-place mutation (lifting `written_back`'s `future`/`err`/`jni` refusals in `nightly/extract/src/collect.rs`), keeping existing sync infallible copy-back for opaque values and all-`pub` records/enums and keeping returning a borrow of a copied record refused.

Non-goals: replacing sync infallible copy-back on records/enums/opaque values, or changing `rust2-std`'s `std_ref` ABI.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ split [#1530](https://github.com/kixel-ai/rust2/issues/1530) out of `references` onto `RefMut<T>` and the split per-language crates so the core `std_ref` ABI lands smaller (rejected: keeping `#1530` folded into a monolithic `references.md` PR).

- Lift `written_back`'s `future`, `err`, and `jni` refusals in `nightly/extract/src/collect.rs` (the shared guard for records, enums, and opaque values) and emit `RefMut<T>` in-place mutation across the split per-language crates.
- Keep existing sync infallible copy-back for opaque values and [value-gaps](https://github.com/kixel-ai/rust2/pull/1519)'s all-`pub` records/enums, and keep returning a borrow of a copied record refused.
- Add differential tests across bindings covering: a mutation before `Err` staying visible through the same node even in a throwing binding, pre-call refusal without mutation, and a suspended or cancelled future holding then releasing its exclusive borrow across records, enums, and opaque values.

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value-node `RefMut<T>` runtime
- [tuples-results-futures](/quest/m1/ffi-refs/tuples-results-futures.md) - gives a future's start the twin that holds an `async` method's `RefMut<T>` across polls
- [Split rust2-ffi into stable per-language crates](/quest/m1/ffi-split/README.md) - isolates each language backend before wiring per-language `RefMut<T>` methods

## Closes

- [#1530](https://github.com/kixel-ai/rust2/issues/1530)
