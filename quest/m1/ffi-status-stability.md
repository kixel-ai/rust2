# [M] Always emit status on handle-taking functions instead of whole-program checked analysis

## Goal

Replace the whole-program `checked[i]` analysis in `ffi/src/abi.rs` so every function, method, and trait helper that takes, holds, or borrows an object handle (including leaf object getters like `Plain::count` and `Meter_count`, free functions taking handles, record/enum methods with handle parameters, and object/record/enum trait functions such as `_clone`, `_eq`, `_to_string`, and `_debug`) always takes `int32_t *status` (and throws in Swift), omitting `status` only when no object handle check can fail, eliminating silent cross-function C ABI and Swift source breaks whenever a type adds `&mut self` or a sibling crate is exported.

Non-goals: removing leaf calling-convention optimizations (`ffi/extract/src/leaf.rs`), which stay active to skip blocking/GIL/callback hops independently of `status`, or adding `status` to pure value/record/enum functions that carry no object handle.

## Plan

Today `ffi/src/abi.rs` decides `checked[i]` globally across the entire exported crate family (whether any method anywhere takes `&mut self`, moves `self`, or lends it to a closure), controlling `status` on object methods, free functions and record/enum methods taking handle parameters (`abi.rs:1582`), object trait helpers (`traits_status`, `abi.rs:1588`), and record/enum trait functions holding handles (`value_status`, `abi.rs:1596`). Adding a single `&mut self` method or splitting `moq` into multi-package exports silently flips `checked[i]` from `false` to `true`, breaking unrelated C and Swift signatures. Meanwhile, a leaf proof (`Abi::leaf`) proves only that a body does not block or run callbacks; its handle borrow or `OUTLIVED` check (such as `Meter_count` on a cleared lent `Meter` or `Plain::count` under an exclusive borrow) can still fail and must remain recoverable.

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ always emit `status` (and Swift `throws`) whenever a function takes, holds, or borrows an object handle (keeping leaf proofs as calling-convention optimizations independent of `status`), omitting `status` only for pure values with no handle check that can fail (rejected: keeping `checked[i]` per-type within its own crate only; keeping whole-program `checked[i]` and relying on `--baseline`).

- Remove the whole-program `checked[i]` inference in `ffi/src/abi.rs` so every object method (leaf getters included), free function or value method taking/holding a handle, and object/value trait helper holding a handle always carries `status`.
- Keep `Abi::leaf` optimizations orthogonal to `status`: leaf handle getters keep their fast calling convention while returning `Status` on `OUTLIVED`/`Exclusive`/`Moved` instead of aborting.
- Handle pre-change `--baseline` `api.json` comparisons cleanly: detect the one-time ABI addition of `int32_t *status` against older `api.json` baselines (by computing the baseline's legacy `checked[i]` signature or stamping the schema version and rejecting baselines that cannot establish the old signature) so `--baseline` never misses the initial break.
- Update C, C++, Swift, and other backends plus `ffi/surface/*`, `ffi/README.md`, and `ffi/tests/*` to reflect the local, stable rule.
- Add regression tests verifying that:
  1. Adding a `&mut self` method to an object does not change the generated C or Swift signature of existing `&self` methods, free functions taking `&Obj`, or trait helpers (`_clone`, `_eq`, `_to_string`).
  2. Leaf object getters (`Plain::count` under exclusive borrow, `Meter_count` after owner clear) still return recoverable `Status` errors (`Exclusive`, `Outlived`) instead of aborting.

## Related

- [Ref and RefMut](/quest/m1/ffi-refs/README.md) - aligns handle signatures with explicit runtime-checked borrows
- [Split rust2-ffi into stable per-language crates](/quest/m1/ffi-split/README.md) - removes cross-crate whole-program ABI coupling
