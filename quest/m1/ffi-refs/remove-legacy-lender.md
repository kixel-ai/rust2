# [S] Delete the legacy lending forms and give C's twins their plain names

## Goal

`std_ref` is the only way any binding crosses a borrow: C's legacy forms of every function that has a `_ref` twin, `Object::lent`, `Lender`, `Object::lender_local`, and their glue in `ffi/std/lib.rs` and the C-ABI glue generator are gone, and each twin takes its function's plain name (`X_get_ref` to `X_get`, `<T>_clone_ref` to `<T>_clone`, [PR #1666](https://github.com/kixel-ai/rust2/pull/1666)'s `api_first_word_ref` to `api_first_word`), batched into the next release with no compatibility path.

Non-goals: changing `std_ref`'s four-word ABI, `<T>_as_ref`/`<T>_as_mut` and `<prefix>_buf_as_ref`/`<prefix>_str_as_ref` (already the only forms), or any migrated binding's public API beyond the C names.

## Plan

Decided 2026-12-12 (maintainer): no legacy support, and new names win ([README.md](/quest/m1/ffi-refs/README.md)). This quest runs last, after the last binding migrates: each language's quest in ffi-native-surfaces switches over in place with no dual surface, and C keeps its `_ref` names and legacy forms until this quest deletes them (rejected: deleting now with refusals in unmigrated bindings; one XL PR migrating every binding).

- Delete C's legacy form of each function that has a twin and the `_ref` naming, so the naming fixpoint in `abi.rs` names each `std_ref` form as its function, [PR #1666](https://github.com/kixel-ai/rust2/pull/1666)'s `&str`/`&[u8]` twins included. [PR #1653](https://github.com/kixel-ai/rust2/pull/1653)'s `c` feature gate stays only around what C alone still calls, such as `<prefix>_ref_bytes` if no other binding calls it, and is deleted with `rust2_ffi_c_abi`'s `c` arm if nothing is left.
- Delete `Object::lent`, `Lender`, `Object::lender_local`, borrowed-return cloning, and every helper only they use, from `rust2-std` and each binding's runtime.
- Update `ffi/README.md`'s `_ref` twins and lent-handle sections to describe the one form, `abi.txt`, and the `surface/` snapshots; `ffi/tests/abi.rs` and every binding's differential suite pass with only `std_ref`.

## Required

- [C++23](/quest/m1/ffi-native-surfaces/cpp23.md) - moves C++ off C's legacy forms
- [Swift 6.4](/quest/m1/ffi-native-surfaces/swift64.md) - moves Swift off C's legacy forms
- [Go](/quest/m1/ffi-native-surfaces/go.md) - moves Go off C's legacy forms
- [TypeScript](/quest/m1/ffi-native-surfaces/ts.md) - moves web off C's legacy forms and Node off `Object::lent`/`Lender`
- [Python](/quest/m1/ffi-native-surfaces/python.md) - moves Python off `Object::lent`/`Lender`
- [Kotlin](/quest/m1/ffi-native-surfaces/kotlin.md) - moves Kotlin off `Object::lent`/`Lender`
- [values](/quest/m1/ffi-refs/values.md) - gives a borrowed value a `std_ref` form to keep
- [reserve-commit](/quest/m1/ffi-refs/reserve-commit.md) - gives a borrowed value holding handles a `std_ref` form to keep
- [non-send](/quest/m1/ffi-refs/non-send.md) - gives a borrow of a non-`Send` object a `std_ref` form to keep
- [tuples-results-futures](/quest/m1/ffi-refs/tuples-results-futures.md) - gives tuple, `Result`-error, and future borrows a `std_ref` form to keep
