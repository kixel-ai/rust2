# [L] Propagate panics in hand-written comparisons and Borrow in rust2-lean

## Goal

Eliminate silent `Rust.compared` panic and divergence swallowing for hand-written `PartialEq`, `Ord`, and `Borrow` reached through Lean instances, derived comparisons, `BTreeMap`/`BTreeSet` operations, `slice::contains`, `min`/`min_by_key`, and generic `Ord` bounds so generated Lean matches Rust's panic semantics or refuses at the span. Non-goal: modeling `std::collections::BTreeMap`'s internal B-tree node layout.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1533](https://github.com/kixel-ai/rust2/issues/1533), following [#1526](https://github.com/kixel-ai/rust2/pull/1526#issuecomment-7505338143)):

- ✅ Thread `Rust.M` comparators and `Borrow` through derived `BEq`/`Ord`, `BTreeMap`/`BTreeSet` (including `*By` lookups, mutations, and ranges), `slice::contains`, `min`/`min_by_key`, and generic `Ord` bounds, keeping a pure fast path for known-total types so existing pure proofs stay clean, and delete `Rust.compared` once no effectful path silently defaults (rejected: closing and keeping `driver/lean/README.md`'s documented caveat; proving `Path::as_str` pure/total in MIR analysis and refusing monadic `PartialEq`/`Ord`/`Borrow` in instances and maps).

Root cause (from [#1526](https://github.com/kixel-ai/rust2/pull/1526)):

- `Rust.compared` (`driver/lean/lean/Rust.lean`) wraps monadic hand-written `PartialEq::eq`, `Ord::cmp` (`driver/lean/src/lower/compare.rs`), and `Borrow::borrow` (`driver/lean/src/lower/model.rs`) for pure Lean instances and collection models, silently returning `default` (`false`, `.lt`, `""`) when the impl panics or diverges.

Implementation:

- Keep a pure path for types whose comparisons and `Borrow` are known total so pure `BTreeMap`/`BTreeSet` proofs (such as `DeadHop.lean`) do not gain monadic noise.
- For types with monadic `PartialEq`, `Ord`, or `Borrow`, emit monadic comparison/lookup plumbing (`Rust.BEq`/`Rust.Ord` or explicit monadic combinators) for derived ADTs and containers (`Option`, `Array`, `Vector`, `Prod`, `Except`, `Reverse`, `VecDeque`, `BTreeMap`, `BTreeSet`), `slice::contains`, `Iterator::min`/`min_by_key`, and generic `<T: Ord>` bounds, evaluating only comparisons and `Borrow` calls actually reached (preserving short-circuiting on derived comparisons and empty lookups, and stopping sorted-list lookups on `.gt` as `insertIn` does rather than scanning past greater keys, without a blanket prepass).
- Delete `Rust.compared` once no effectful path uses it, and update `driver/lean/README.md` to document explicitly that because `Rust.BTreeMap`/`Rust.BTreeSet` are list-backed (and `get_mut` lenses re-run lookups), a panicking `Ord`/`Borrow` propagates panics rather than returning defaults, without promising identical key-visit order to `std`'s B-tree.
- Add differential fixture tests covering a panicking comparator on an actually visited map/set operation, a panicking `Borrow` lookup alongside an empty lookup that never borrows, and a derived `==`/order both hitting a panicking field and short-circuiting before it.

## Closes

- [#1533](https://github.com/kixel-ai/rust2/issues/1533)
