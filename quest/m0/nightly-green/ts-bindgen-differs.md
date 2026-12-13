# [M] The bindgen fixture's wasm agrees with native Rust on every salt

## Goal

`rust2-ts-tests::fixtures bindgen` passes on every salt, so the nightly `Packages` job's `just ts test` stops failing on a draw. Non-goals: pinning the salt or narrowing the cases.

## Plan

Found by [#1705](https://github.com/kixel-ai/rust2/pull/1705)'s branch nightly ([run 49076670884](https://github.com/kixel-ai/rust2/actions/runs/49076670884), job `Packages`): of 5073 cases at salt `0x4bfa3244dc4d4d00`, one differs, on input `classes 0a00c500a5c200f757b1f8ad22fff7ff62ff3fef140020fe4eff73bdfff3005a15d0cc0c51`. Native and the wasm agree through `x 4609434218613702656`, then print different second `x` values (`18446743123...` against `18444491323...`), so one of the fixture's integer or float operations on that line diverges. Main's run before passed, on another salt.

- Rerun the case with that salt and input, minimize it to the operation, and fix rust2-ts's lowering of it, adding the input as a fixed case.
