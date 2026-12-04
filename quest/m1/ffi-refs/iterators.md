# [L] Export lazy returned iterators on top of Ref and RefMut

## Goal

`rust2-ffi` preserves Rust's exact laziness, short-circuit panic avoidance, and drop order for returned iterators (including custom borrowing iterators such as `moq`'s `Path::parts()`), deleting eager `DRAINED` collection from [kixel-ai/rust2#707](https://github.com/kixel-ai/rust2/pull/707) and exposing lazy `next()` yielding `Ref<Item>` / `RefMut<Item>` (with epoch invalidation on each step and no synthesized `collect()`) across every binding before `moq` locks v1.

## Plan

Implement the iterator design settled by the [Ref and iterator spike](/quest/m1/ffi-refs/spike.md) on top of [Ref<T> and RefMut<T>](/quest/m1/ffi-refs/references.md):

- Delete the `DRAINED` eager-collection whitelist in `ffi/src/collect.rs` (introduced in [kixel-ai/rust2#707](https://github.com/kixel-ai/rust2/pull/707)), which ran filter predicates on items callers never requested.
- Export returned iterators lazily with `next()` mutating the iterator's internal item slot, bumping the iterator's epoch on each call, and returning `Ref<Item>` / `RefMut<Item>` (or copying `Copy` items as settled by the spike), without synthesizing `collect()`.
- Apply the spike's settled rule for borrowing structs on `Send + !Sync` sources and for concrete/named iterator types (`Range`, records, enums, owned `'static` objects).
- Prove laziness, early drop, short-circuit panic avoidance, `Outlived` invalidation across `next()` steps, borrow checks, and drop order differentially against native Rust in `ffi/fixtures/api` and on `moq`'s `Path::parts()` and catalog iterators across every binding.

## Required

- [Ref<T> and RefMut<T>](/quest/m1/ffi-refs/references.md) - provides the runtime-checked `Ref<T>` / `RefMut<T>` wrappers yielded by `next()`

## Closes

- [#1173](https://github.com/kixel-ai/rust2/issues/1173)
