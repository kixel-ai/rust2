# [S] Home calls making a !Send value with possibly-empty !Send container params

## Goal

Generate `_homed` dispatch twins for calls that produce or expose a `!Send` value whenever no parameter or value receiver is guaranteed to carry a `!Send` handle (including lists, records, enums, tuples, boxes, and refs), routing to the first present handle's home or to a fresh home across all bindings. Non-goal: changing multi-home conflict rejection rules.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1512](https://github.com/kixel-ai/rust2/issues/1512)): ✅ fix in m1 (rejected: closing and accepting stranded `!Send` values for these container shapes).

Root cause (widened by [#1506](https://github.com/kixel-ai/rust2/pull/1506) and [#1490](https://github.com/kixel-ai/rust2/pull/1490)):

- `Abi::homed` in `ffi/src/abi.rs` only treats top-level `Type::Option` and `&mut Option` as possibly absent (`Abi::optional`), and checks `receiver_ty.is_some_and(unsent)` unconditionally. A call such as `fn f(badges: Vec<Badged>) -> Local` invoked with an empty list (or a record/enum/tuple/box/ref whose `!Send` handles may all be absent) receives no `_homed` twin, so on Node, Dart, Go, and React Native it executes on an ephemeral worker thread and strands the returned `!Send` value.

Implementation:

- Replace `Abi::optional` and the unconditional `receiver` check in `ffi/src/abi.rs` with a recursive `guaranteed_unsent(&self, ty: &Type) -> bool` helper (`Object` -> `!send`; `Ref`/`Box` -> recurse; `Option`/`List` -> `false`; `Tuple`/`Record` -> `any`; `Enum` -> non-empty and `all` variants have `any`).
- Bind the reader context `w` in `glue::homed` (`ffi/src/glue.rs`) before inspecting nested parameter/receiver homes via `Gen::home`, preserving [#1490](https://github.com/kixel-ai/rust2/pull/1490)'s read-before-lift routing and multi-home conflict errors.
- Add fixture functions covering empty and populated lists, handle-free and handle-carrying enum variants, optional-handle records/tuples, and conflicting-home errors, exercised differentially across every binding (including use and drop after return).

## Closes

- [#1512](https://github.com/kixel-ai/rust2/issues/1512)
