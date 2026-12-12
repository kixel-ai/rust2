# [M] Keep legacy C names fixed beside the std_ref surface's names

## Goal

No name C's `std_ref` surface adds renames a legacy C name. Today the surface's names claim a rank in `Abi::new`'s naming and step legacy names that clash. A function's `_ref` twin ranks as its function's respelled name, so a `get`/`get_ref` method pair renames the legacy `X_get` to `X_get_2`. `<T>_as_ref`, `<T>_as_mut`, and the std trait twins (`<T>_clone_ref`, ...) are claimed as type-made names, so an inherent `as_ref` or `clone_ref` method's legacy `X_as_ref` or `X_clone_ref` steps too. Neither snapshot under `ffi/surface/` has such a clash yet, and the baseline lock reports one with a span. Found in [PR #1515](https://github.com/kixel-ai/rust2/pull/1515).

## Plan

- Settle the rule below once for every added name, then apply it in `ffi/c/src/abi.rs`'s naming fixpoint without reopening the hang `lock::tests::a_trait_twin_keeps_its_type_s_name` guards.
- Add `api` fixture items for each clash (a `get`/`get_ref` pair, an inherent `as_ref`, an inherent `clone_ref`) and a `lock` test per clash that fails if a legacy name moves.
- Correct `ffi/README.md`'s naming section to state the rule.

## Waiting

- Maintainer: May a name the `std_ref` surface adds (a function's `_ref` twin, `<T>_as_ref`/`<T>_as_mut`, a std trait twin) step a legacy C name it clashes with?
  - Rank every added name below every legacy name (Recommended) - only the added name steps, so a legacy C name never moves while the legacy forms remain; remove-legacy-lender renames the twins anyway
  - Keep today's ranks - no code, but adding a twin can rename a stable legacy C name, which the baseline lock then reports as a break

## Related

- [remove-legacy-lender](/quest/m1/ffi-refs/remove-legacy-lender.md) - deletes the legacy forms and renames the twins
