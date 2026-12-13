# [M] The bindgen fixture agrees on a signaling NaN on every salt

## Goal

`rust2-ts-tests::fixtures bindgen` passes on every salt, so the nightly `Packages` job's `just ts test` stops failing on a draw. Non-goals: pinning the salt or narrowing the cases.

## Plan

Found by [#1705](https://github.com/kixel-ai/rust2/pull/1705)'s branch nightly ([run 49076670884](https://github.com/kixel-ai/rust2/actions/runs/49076670884), job `Packages`). The oracle (`nightly/ts/tests/oracle.ts`) compares native Rust built to wasm against the translated TypeScript. One of 5073 cases at salt `0x4bfa3244dc4d4d00` differs, on input `classes 0a00c500a5c200f757b1f8ad22fff7ff62ff3fef140020fe4eff73bdfff3005a15d0cc0c51`. That input passes the signaling NaN `0xfff7ff22adf8b157` to `point.set_x` (`nightly/ts/fixtures/bindgen/src/harness.rs`). The wasm prints it back quieted (`0xffffff22adf8b157`), and the translation prints it unchanged: they differ only in the quiet bit. `nightly/ts/README.md` already documents that a NaN's payload is the engine's choice.

- Rerun that salt and input, find which side quiets the NaN and where, and decide whether the harness should compare NaN bits it cannot promise (normalize or skip them) or the translation should match the wasm. Then add the input as a fixed case.
