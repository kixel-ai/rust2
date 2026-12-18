# [L] Export lazy returned iterators on top of Ref and RefMut

## Goal

`rust2-ffi` preserves Rust's exact laziness, short-circuit panic avoidance, non-lending item lifetimes, and drop order for returned iterators (including custom borrowing iterators such as `moq`'s `Path::parts()`), deleting eager `DRAINED` collection from [kixel-ai/rust2#707](https://github.com/kixel-ai/rust2/pull/707) and exposing lazy `next()` (moving owned items out by value and yielding `Ref<Item>` / `RefMut<Item>` tied to their source lender for borrowed items, with no synthesized `collect()`) across every binding before `moq` locks v1.

## Plan

Implement the iterator design the [Ref and iterator spike](/bench/ffi/refs.md) settled, on top of [Ref and RefMut](/quest/m1/ffi-refs/README.md):

- Delete the `DRAINED` eager-collection whitelist in `nightly/extract/src/collect.rs` (introduced in [kixel-ai/rust2#707](https://github.com/kixel-ai/rust2/pull/707)), which ran filter predicates on items callers never requested.
- Export returned iterators lazily with `next()` moving owned `Item` values out to the caller (copying only sized `Copy + 'static` items, so a `&str` item such as `Path::parts()`'s is a `Ref<str>`) and lending borrowed `&T` / `&mut T` items as `Ref<T>` / `RefMut<T>` whose lender set is derived from the yielded reference's own lifetime (not the iterator's full lender chain) so earlier items stay valid across subsequent `next()` calls and after dropping unrelated iterator inputs, without synthesizing `collect()`.
- Give every borrowing struct Rust's own `Send`, so one on a `Send + !Sync` lender lives on its home thread through the `_homed` dispatch, holding no lock on its lender between calls unless it has drop glue, and apply the same rules to concrete/named iterator types (`Range`, records, enums, owned `'static` objects).
- Lend a drop-glue struct's items through its life lock, as the spike settled: the item's call takes the hold shared for a `Sync` referent and on one thread or exclusively otherwise, a `RefMut` item's own node still locks exclusively, closing the struct neither bumps the root's epoch nor clears `LENT_MUT`, the hold is counted per lender, by the struct and by each item with drop glue of its own (such as a guard) for only the lenders its lifetimes name, each released after its last keeper drops, and the fallback to locking that root is atomic with that release.
- Update `ffi/README.md` (including its iterator mapping row and per-language binding sections), `ffi/FACADE.md`, and generated binding surfaces.
- Prove laziness, early drop, short-circuit panic avoidance, item validity across multiple `next()` calls (owned and borrowed), dropping a separately borrowed receiver while a yielded `&'b Entry` stays valid, `Outlived` invalidation when the item's own lender mutates or drops, borrow checks, and drop order differentially against native Rust in `ffi/fixtures/api` and on `moq`'s `Path::parts()` and catalog iterators across every binding.
- In TypeScript (`rust2-wasm` / `rust2-node`), make lazy owned-item iterators inherit from `Iterator.prototype` (when available) so callers get native lazy `.map()`, `.filter()`, `.take()`, and `.toArray()` while keeping `[Symbol.dispose]`, leaving borrowed `Ref<T>`/`RefMut<T>` iterators off `Iterator.prototype` so `.toArray()` cannot violate the no-synthesized-collect rule or escape a scoped borrow (moved here from `ts-platform-ergonomics.md` on 2026-12-17 so `m0/web` does not block on non-web FFI migrations).
- Note (decided 2026-12-04, amended 2026-12-12): Python's borrowing iterators return the `Loan[T]` context manager established in [ffi-native-surfaces/python.md](/quest/m1/ffi-native-surfaces/python.md) directly here in `m1` so Python's v1 return shape never breaks; additive Go `iter.Seq2[Item, error]`, Kotlin `inline` `with*`, and TS `ScopedRef` `with*` wrappers build on top of this quest in [ffi-ergonomics](/quest/m2/ffi-ergonomics/README.md) in `m2`.
- Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`): ✅ gate all-binding iterator export on values and [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) (including Python `Loan[T]`), and split reusable borrowing-object runtime/C support (lifetime-aware access, clone, move, teardown, and per-lender holds including guards yielded by drop-free iterators, verified under `loom`) into a first milestone before replacing eager `Function.collect` across every binding (rejected: starting all-binding iterator export ahead of `ffi-refs/values` and non-C native surfaces).

## Required

- [Native-feeling Ref and RefMut surfaces per binding](/quest/m1/ffi-native-surfaces/README.md) - migrates non-C bindings (including Python `Loan[T]`, via `ffi-refs/values`) onto `std_ref` before all-binding iterator export
- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m0/web/ts-surface.md) - migrates TypeScript (`rust2-wasm` and `rust2-node`) onto `std_ref` before all-binding iterator export

## Closes

- [#1173](https://github.com/kixel-ai/rust2/issues/1173)
