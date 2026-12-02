# [L] Preserve laziness when exporting a returned iterator in rust2-ffi

## Goal

`rust2-ffi` preserves Rust's exact laziness semantics on returned iterators before `moq` locks v1: bulk `Vec` collection is used only when the iterator and every adaptor predicate are proven pure and panic-free, and all other returned iterators cross as lazy borrowing iterator handles across every binding.

Non-goal: turning proven-pure small iterators into slow per-item FFI calls.

## Plan

Today `ffi/src/collect.rs` (`DRAINED` list, including `iter::Filter`) eagerly drains whitelisted std/serde_json iterators into a `Vec` at call time without proving that a `Filter` closure is side-effect-free and panic-free, violating `AGENTS.md`'s laziness rule (an arbitrary predicate runs on items a caller never asks for). Meanwhile custom iterators such as `moq_pattern::Parts<'_>` (`Path::parts()`) are refused and left out of the export entirely.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Hybrid: keep bulk `Vec` collection only when the iterator and its predicates (such as `Filter`) can be proven pure and panic-free via `leaf` analysis; otherwise default to a lazy borrowing iterator handle across all bindings, minimizing refusals on safe Rust (rejected: purity-gated bulk `Vec` that refuses custom/impure iterators; lazy handles for all iterators including proven-pure ones).

Guidance:

- Require `leaf` purity/non-panicking proof for `Filter` (and any closure-bearing adaptor) before admitting a returned iterator to the eager bulk-`Vec` fast path. Keep proven-pure iterators (such as `moq`'s `enabled()` and `iter()`, and pure custom iterators if provable) on the fast bulk-`Vec` path.
- For returned iterators whose laziness is observable or not proven pure (impure `Filter`, custom iterators with side effects or panics, infinite or stateful iterators), export a lazy iterator handle with `next()` and borrow tracking tied to the borrowed receiver's lifetime (checked at runtime via the borrow table and disposable in every binding, matching Rust drop order and borrow exclusivity).
- Prove exact laziness, short-circuit panic avoidance, borrow exclusivity while live, and drop order with differential tests against native Rust in `ffi/fixtures/api` across every binding.

## Closes

- [#1173](https://github.com/kixel-ai/rust2/issues/1173)
