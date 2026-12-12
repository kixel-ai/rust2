# [S] Translate TryInto of a slice into an array

## Goal

[rust2-ts](/nightly/ts/README.md) refuses `chunks_exact(N).map(|c| c.try_into().unwrap())` into `[u8; N]`, an idiom common in stock crates, with `unsupported call to <&[u8] as std::convert::TryInto<[u8; 4]>>::try_into`. [kixel-ai/rust2#1655](https://github.com/kixel-ai/rust2/pull/1655) hit this in the stock fixture and worked around it with `copy_from_slice`. `TryInto` and `TryFrom` of a slice into an array, of bytes and of other elements, translate with std's `TryFromSliceError`. A `lang` differential case covers each length, matching and not.

Non-goals: `TryFrom<Vec<T>>` or `TryFrom<Box<[T]>>` into an array, whose error returns the input.

## Plan

- Array references already translate: `<&[T; N]>::try_from(&[T])` and its `&mut` form lower through `rs.sliceTryAsArray` and `rs.TryFromSliceError` (`nightly/ts/runtime/rs.ts`), covered in `fixtures/lang/slices/src/arrays.rs`. Add the owned `[T; N]` impls (`TryFrom<&[T]>` and `TryFrom<&mut [T]>`, `T: Copy`) beside them, copying the slice into a fresh array on a length match, through the same error type, so `try_into` resolves through std's blanket impl with no separate path.
- Add `lang/slices` cases for bytes and for another element type (such as `u32`), each through `try_into` and `try_from`, of a matching and a mismatched length, including `chunks_exact(N).map(|c| c.try_into().unwrap())`, and show that writing to the result leaves the source unchanged.
- Replace [#1655](https://github.com/kixel-ai/rust2/pull/1655)'s `copy_from_slice` workaround in `nightly/ts/fixtures/stock/src/cast.rs`'s `chunks` with `c.try_into().unwrap()`, and regenerate its `expected/`.
