# [S] Export async, Result, and JNI &mut self methods on values through RefMut

## Goal

Export `async`, `Result`-returning, and JNI `&mut self` methods on records, enums, and opaque values through `RefMut<T>` in-place mutation (lifting `written_back`'s `future`/`err`/`jni` refusals in `nightly/extract/src/collect.rs`), keeping existing sync infallible copy-back for opaque values and all-`pub` records/enums and keeping returning a borrow of a copied record refused.

Non-goals: replacing sync infallible copy-back on records/enums/opaque values, or changing `rust2-std`'s `std_ref` ABI.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ split [#1530](https://github.com/kixel-ai/rust2/issues/1530) out of `references` onto `RefMut<T>` and the split per-language crates so the core `std_ref` ABI lands smaller (rejected: keeping `#1530` folded into a monolithic `references.md` PR).

- Lift `written_back`'s `future`, `err`, and `jni` refusals in `nightly/extract/src/collect.rs` (the shared guard for records, enums, and opaque values) and emit `RefMut<T>` in-place mutation across the split per-language crates.
- Keep existing sync infallible copy-back for opaque values and [value-gaps](https://github.com/kixel-ai/rust2/pull/1519)'s all-`pub` records/enums, and keep returning a borrow of a copied record refused.
- Add differential tests across bindings covering: a mutation before `Err` staying visible through the same node even in a throwing binding, pre-call refusal without mutation, and a suspended or cancelled future holding then releasing its exclusive borrow across records, enums, and opaque values.

Decided 2026-12-15 (afk, /quest-afk): Use each binding's native `RefMut<T>` for these receivers once the binding supports value nodes. C already has value nodes, but the other bindings still use lent handles and Kotlin's JNI adapter cannot take a `std_ref`. Adding a temporary copy-back path would lose mutations on exceptions and release the receiver too early for futures.

## Required

- [Native Ref and RefMut surfaces](/quest/m1/ffi-native-surfaces/README.md) - supplies the value-node conversions and borrow lifetimes for non-web bindings, including Kotlin for JNI
- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m0/web/ts-surface.md) - supplies the value-node conversions and borrow lifetimes for TypeScript

## Closes

- [#1530](https://github.com/kixel-ai/rust2/issues/1530)
