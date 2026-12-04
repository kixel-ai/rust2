# [L] Preserve laziness when exporting a returned iterator in rust2-ffi

## Goal

Across every binding, creating, advancing, collecting, and dropping a returned Rust iterator preserves when its work happens, when the iterator drops, and when its source borrows end.

## Plan

The [2026-12-03 maintainer decision after /quest-advice](https://github.com/kixel-ai/rust2/pull/1282#issuecomment-7385053555) supersedes the hybrid plan from 2026-12-01.

- ✅ Use lazy handles uniformly. Expose `next() -> Option<Item>` and a consuming `collect(self) -> Vec<Item>` that collects the remainder in one crossing. Delete the eager drain allowlist and the effect proof. Rejected both the MIR-proven and type-only hybrid designs.
- ✅ Keep existing lossless return mappings that can carry any source borrows. Objects and opaque `Copy` values gain the trait operations where the item maps and no inherent member takes the name. Ranges, records, and enums stay plain values. Use generated handles for other returned iterators. [Maintainer decision](https://github.com/kixel-ai/rust2/pull/1282#issuecomment-7390515751)
- ✅ Prove equivalent outlives bounds at a common non-static lifetime for input loans the iterator holds together. Keep static-only trait bounds subject to the ordinary refusal. [Maintainer decision](https://github.com/kixel-ai/rust2/pull/1282#issuecomment-7390003827)
- ✅ Refuse a retained loan from a callback-lent source at iterator acquisition with the binding's borrow error. Keep acquisition and close on owned sources working inside callbacks. Bump `rust2-std` to the next patch and let main publish it on landing. Rejected a separate staged release and a new callback-scoped acquisition contract. [Maintainer decision](https://github.com/kixel-ai/rust2/pull/1282#issuecomment-7394054046)
- ✅ Refuse returned iterators that retain a shared borrow of a non-`Sync` object or a view it can lend. Keep ordinary dispatch for supported signatures, including exclusive loans and owned iterators. Hold a future's non-`Sync` lenders exclusively through poll and cancellation. This supersedes the earlier loan-scoped homing plan. [Maintainer decision](https://github.com/kixel-ai/rust2/pull/1282#issuecomment-7399214165)
- ✅ Refuse returned mutable references to named iterator objects. Preserve the named methods on owned returns and omit synthesized methods whose items would keep an exclusive source loan.
- ✅ Refuse items with a source lifetime in a yielded handle, and refuse mutable reference items with a source span. Check regions before erasure so an independently valid `Guard<'static>` can cross. Rejected extending the runtime to attach source loans to individual items in this change.
- ✅ Keep ordinary `Option<Item>` for `next()`, including a later item after `None` from a non-fused iterator. Keep unit and optional item refusals. Rejected adding a separate yield tag for those two shapes or for every item.
- ✅ Run the same Rust transcript through every binding. Compare predicate timing, early drop, and collection after partial iteration. Check that dropping or collecting releases an exclusive receiver borrow after the iterator's destructor runs.

## Closes

- [#1173](https://github.com/kixel-ai/rust2/issues/1173)
