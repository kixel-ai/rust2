# [S] Delete the legacy lending forms and give C's twins their plain names

## Goal

`std_ref` is the only way any binding crosses a borrow: C's legacy forms of every function that has a `_ref` twin, `Object::lent`, `Lender`, `Object::lender_local`, and their glue in `ffi/std/lib.rs` and the C-ABI glue generator are gone, and each twin takes its function's plain name (`X_get_ref` to `X_get`, `<T>_clone_ref` to `<T>_clone`, [PR #1666](https://github.com/kixel-ai/rust2/pull/1666)'s `api_first_word_ref` to `api_first_word`), batched into the next release with no compatibility path.

Non-goals: changing `std_ref`'s four-word ABI, `<T>_as_ref`/`<T>_as_mut` and `<prefix>_buf_as_ref`/`<prefix>_str_as_ref` (already the only forms), or any migrated binding's public API beyond the C names.

## Plan

Decided 2026-12-12 (maintainer): no legacy support, and new names win ([README.md](/quest/m1/ffi-refs/README.md)).

- Delete C's legacy form of each function that has a twin and the `_ref` naming, so the naming fixpoint in `abi.rs` names each `std_ref` form as its function, [PR #1666](https://github.com/kixel-ai/rust2/pull/1666)'s `&str`/`&[u8]` twins included. [PR #1653](https://github.com/kixel-ai/rust2/pull/1653)'s `c` feature gate stays only around what C alone still calls, such as `<prefix>_ref_bytes` if no other binding calls it, and is deleted with `rust2_ffi_c_abi`'s `c` arm if nothing is left.
- Delete `Object::lent`, `Lender`, `Object::lender_local`, borrowed-return cloning, and every helper only they use, from `rust2-std` and each binding's runtime.
- Update `ffi/README.md`'s `_ref` twins and lent-handle sections to describe the one form, `abi.txt`, and the `surface/` snapshots; `ffi/tests/abi.rs` and every binding's differential suite pass with only `std_ref`.

## Waiting

- Maintainer: When do C's legacy forms and the lent-handle runtime go, given that C++, Swift, Go, and web call C's legacy forms through the shared C header today, and Python, Kotlin, and Node build their lent handles on `Object::lent`/`Lender`?
  - After the last binding migrates (Recommended) - each binding's quest in ffi-native-surfaces replaces its own use of the legacy path in place, so no binding ever carries both, and this quest deletes what is left once the last lands; nothing regresses for moq meanwhile, at the cost of C keeping the `_ref` suffix and its legacy forms until then
  - Now, refusing in unmigrated bindings - the next PR deletes the legacy forms and lent handles and renames the twins, and every binding that has not migrated refuses at its span each function only `std_ref` now carries (every `&self` or `&T` method of an object in C++, Swift, Go, and web, and every borrowed return of a non-`Clone` object in all six), so moq's non-C bindings lose most object methods until their quests land
  - Now, in one PR migrating every binding - no refusals and no wait, but one XL PR moving C++, Swift, Go, and web off C's legacy forms and Python, Kotlin, and Node off lent handles, ahead of ffi-split's per-crate order and folding six ffi-native-surfaces quests' wiring together

## Required

- [C++23](/quest/m1/ffi-native-surfaces/cpp23.md) - moves C++ off C's legacy forms
- [Swift 6.4](/quest/m1/ffi-native-surfaces/swift64.md) - moves Swift off C's legacy forms
- [Go](/quest/m1/ffi-native-surfaces/go.md) - moves Go off C's legacy forms
- [TypeScript](/quest/m1/ffi-native-surfaces/ts.md) - moves web off C's legacy forms and Node off `Object::lent`/`Lender`
- [Python](/quest/m1/ffi-native-surfaces/python.md) - moves Python off `Object::lent`/`Lender`
- [Kotlin](/quest/m1/ffi-native-surfaces/kotlin.md) - moves Kotlin off `Object::lent`/`Lender`
- [Core std_ref ABI and C references](/quest/m1/ffi-refs/references.md) - gives every borrow a `std_ref` form to keep
