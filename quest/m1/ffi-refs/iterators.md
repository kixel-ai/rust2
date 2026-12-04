# [L] Export lazy returned iterators on top of Ref and RefMut

## Goal

`rust2-ffi` preserves Rust's exact laziness, short-circuit panic avoidance, non-lending item lifetimes, and drop order for returned iterators (including custom borrowing iterators such as `moq`'s `Path::parts()`), deleting eager `DRAINED` collection from [kixel-ai/rust2#707](https://github.com/kixel-ai/rust2/pull/707) and exposing lazy `next()` (moving owned items out by value and yielding `Ref<Item>` / `RefMut<Item>` tied to their source lender for borrowed items, with no synthesized `collect()`) across every binding before `moq` locks v1.

## Plan

Implement the iterator design settled by the [Ref and iterator spike](/quest/m1/ffi-refs/spike.md) on top of [Ref and RefMut](/quest/m1/ffi-refs/references.md):

- Delete the `DRAINED` eager-collection whitelist in `ffi/src/collect.rs` (introduced in [kixel-ai/rust2#707](https://github.com/kixel-ai/rust2/pull/707)), which ran filter predicates on items callers never requested.
- Export returned iterators lazily with `next()` moving owned `Item` values out to the caller (or copying `Copy` items as settled by the spike) and lending borrowed `&T` / `&mut T` items as `Ref<T>` / `RefMut<T>` whose lender set is derived from the yielded reference's own lifetime (not the iterator's full lender chain) so earlier items stay valid across subsequent `next()` calls and after dropping unrelated iterator inputs, without synthesizing `collect()`.
- Apply the spike's settled rule for borrowing structs on `Send + !Sync` sources and for concrete/named iterator types (`Range`, records, enums, owned `'static` objects).
- Update `ffi/README.md` (including its iterator mapping row and per-language binding sections), `ffi/FACADE.md`, and generated binding surfaces.
- Prove laziness, early drop, short-circuit panic avoidance, item validity across multiple `next()` calls (owned and borrowed), dropping a separately borrowed receiver while a yielded `&'b Entry` stays valid, `Outlived` invalidation when the item's own lender mutates or drops, borrow checks, and drop order differentially against native Rust in `ffi/fixtures/api` and on `moq`'s `Path::parts()` and catalog iterators across every binding.

## Required

- [Ref<T> and RefMut<T>](/quest/m1/ffi-refs/references.md) - provides the runtime-checked `Ref<T>` / `RefMut<T>` wrappers yielded by `next()`

## Closes

- [#1173](https://github.com/kixel-ai/rust2/issues/1173)
