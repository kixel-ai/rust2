# [M] Export mutable byte and text borrows in every binding

## Goal

The crate corpus exports `termcolor` again. In every binding, a returned `&mut [u8]` or `&mut str` crosses as a checked mutable borrow or is refused at its span.

## Plan

[The corpus job](https://github.com/kixel-ai/rust2/actions/runs/50835384612/job/156893202232) fails on `termcolor`, whose `Buffer::as_mut_slice` returns `&mut [u8]`. The generator reaches `unreachable!("Rust &mut [u8] and &mut str are not Lent::Bytes/Str")` in `ffi/js/src/lib.rs`, and `ffi/wasm/src/emit.rs` has the same arm. `Abi::referent` returns exactly those for both types.

No fixture returns either type, and the other generators look wrong when read (none was run):

- C carries both in the shared `std_bytes_ref` and `std_str_ref`, so the type does not say the borrow is exclusive.
- C++ and Swift read `.shared.raw` from the mutable byte borrow, a field `std_bytes_ref` lacks.
- Kotlin returns the read-only `BorrowedBytes` and `BorrowedStr`.

Plan:

- Add both shapes to the api fixture and its transcript first, so the merge queue shows what each binding does.
- Give both a mutable C carrier, then the checked mutable borrow each binding already has for other types. A caller must not be able to write invalid UTF-8 through `&mut str`.
- Where a target cannot lend the memory safely, refuse the item at its span.
