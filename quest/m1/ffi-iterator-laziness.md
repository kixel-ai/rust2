# [L] Preserve laziness when exporting a returned iterator in rust2-ffi

## Goal

Across every binding, creating, advancing, collecting, and dropping a returned Rust iterator preserves when its work happens, when the iterator drops, and when its source borrows end.

## Plan

The [2026-12-03 maintainer decision after /quest-advice](https://github.com/kixel-ai/rust2/pull/1282#issuecomment-7385053555) supersedes the hybrid plan from 2026-12-01.

- ✅ Use lazy handles uniformly. Expose `next() -> Option<Item>` and a consuming `collect(self) -> Vec<Item>` that collects the remainder in one crossing. Delete the eager drain allowlist and the effect proof. Rejected both the MIR-proven and type-only hybrid designs.
- ✅ Keep exported named iterator objects and their inherent methods. Add the trait operations where the return types map and no inherent member takes the name. Use generated handles for opaque and foreign iterators and for borrowing iterators the named object cannot hold. Rejected factory-specific handles for every return.
- ✅ Refuse items with a source lifetime in a yielded handle, and refuse mutable reference items with a source span. Check regions before erasure so an independently valid `Guard<'static>` can cross. Rejected extending the runtime to attach source loans to individual items in this change.
- ✅ Keep ordinary `Option<Item>` for `next()`, including a later item after `None` from a non-fused iterator. Keep unit and optional item refusals. Rejected adding a separate yield tag for those two shapes or for every item.
- Run the same Rust transcript through every binding. Compare predicate timing, early drop, and collection after partial iteration. Check that dropping or collecting releases an exclusive receiver borrow after the iterator's destructor runs.

## Closes

- [#1173](https://github.com/kixel-ai/rust2/issues/1173)
