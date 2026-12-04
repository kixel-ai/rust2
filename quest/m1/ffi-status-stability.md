# [M] Always emit status on object methods instead of whole-program checked analysis

## Goal

Replace the whole-program `checked[i]` analysis in `ffi/src/abi.rs` so every object method always takes `int32_t *status` (and throws in Swift), omitting `status` only for pure value/record/enum functions and proven leaf getters, eliminating silent cross-method C ABI and Swift source breaks whenever a type adds `&mut self` or a sibling crate is exported.

Non-goals: changing how proven leaf getters (`ffi/src/leaf.rs`) bypass borrow checks, or changing pure value/record/enum signatures.

## Plan

Today `ffi/src/abi.rs` decides `checked[i]` globally across the entire exported crate family (whether any method anywhere takes `&mut self`, moves `self`, or lends it to a closure). Adding a single `&mut self` method or splitting `moq` into multi-package exports silently flips `checked[i]` from `false` to `true`, breaking unrelated `&self` C and Swift signatures.

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ always emit `status` (and Swift `throws`) for object methods, omitting it only for pure values and proven leaf getters (rejected: keeping `checked[i]` per-type within its own crate only; keeping whole-program `checked[i]` and relying on `--baseline`).

- Remove the whole-program `checked[i]` inference in `ffi/src/abi.rs` (keeping `leaf` bypasses and non-object value functions status-free).
- Update C, C++, Swift, and other backends plus `ffi/surface/*`, `ffi/README.md`, and `ffi/tests/*` to reflect the local, stable rule.
- Add a regression test verifying that adding a `&mut self` method to an object does not change the generated signature of existing `&self` methods on that object in C or Swift.

## Related

- [Ref and RefMut](/quest/m1/ffi-refs/README.md) - aligns object method signatures with explicit runtime-checked borrows
- [Split rust2-ffi into stable per-language crates](/quest/m1/ffi-split/README.md) - removes cross-crate whole-program ABI coupling
