# [S] Translate TryInto of a slice into an array

## Goal

[rust2-ts](/nightly/ts/README.md) refuses `chunks_exact(N).map(|c| c.try_into().unwrap())` into `[u8; N]`, an idiom common in stock crates, with `unsupported call to <&[u8] as std::convert::TryInto<[u8; 4]>>::try_into`. [kixel-ai/rust2#1655](https://github.com/kixel-ai/rust2/pull/1655) hit this in the stock fixture and worked around it with `copy_from_slice`. `TryInto` and `TryFrom` of a slice into an array, of bytes and of other elements, translate with std's `TryFromSliceError`. A `lang` differential case covers each length, matching and not.
