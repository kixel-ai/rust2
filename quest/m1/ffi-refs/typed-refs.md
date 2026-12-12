# [M] Type C's std_ref by referent so a borrow of one type never passes as another's

## Goal

C's type checker refuses a borrow of one referent type where a `_ref` twin takes another. Today every object borrow and every `[u8]` borrow is one untyped `std_ref`, and `rt::Object::used*` reads its `ptr` as whatever `T` the twin names. So `api_Book_pages_ref(api_Shelf_as_ref(shelf), &status)` compiles and reads a `Shelf` as a `Book`, as does `api_Book_pages_ref(api_buf_as_ref(buf), &status)` with bytes C chose: memory corruption, not a status. [PR #1666](https://github.com/kixel-ai/rust2/pull/1666) gave `str` its own type, `std_str_ref`, checked to be UTF-8 once as it is made; this quest extends the same pattern to every other referent. Found by `quest review` on PR #1666.

## Plan

- Settle the shape below, then generate it in `ffi/c/src/abi.rs` (`Ty`), `header.rs`, and `glue.rs`, with `rt` mirrors where a type is shared across libraries (`ffi/std/refs.rs`, `ffi/c/runtime/std.h`).
- `<T>_as_ref`, `<T>_as_mut`, every twin, and every std trait twin take and return the typed form. `.bytes`-style fields convert only where Rust converts implicitly (`&str` to `&[u8]`).
- Add an `api_c` check that each mix-up fails to compile, as `str_ref_typed` in `ffi/tests/fixtures.rs` does for `std_str_ref`.

## Waiting

- Maintainer: How should C type a borrow by its referent?
  - One wrapper struct per type (Recommended) - `std_bytes_ref` in `std.h` for `[u8]`, and `<T>_ref`/`<T>_mut` structs per object in each export's header, each wrapping one `std_ref`; C's compiler refuses every mix-up, and the layout and ABI stay `std_ref`'s
  - `std_bytes_ref` only - closes the bytes-as-object case C can now choose bytes for, but keeps object-to-object mix-ups
  - A runtime kind tag in `std_ref` - checks each use instead, but C's types stay untyped, and a type id must share `epoch_and_kind`'s word with the epoch

## Related

- [README](/quest/m1/ffi-refs/README.md) - new names win a clash, so per-object `<T>_ref` struct names keep their rank and a legacy C name steps
- [references](/quest/m1/ffi-refs/references.md) - adds the twins this types
