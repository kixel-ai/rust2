# [M] Swift hands a byte buffer inside a value back to Rust without crashing

## Goal

The generated Swift binding passes back to Rust a value holding a `Vec<u8>` inside an aggregate, such as the nightly shapes' `Object<Bytes>` or `(Vec<u8>, bool)`, without `Rust2Std/std.swift:579: Fatal error: a buffer has no owner to share`, so the nightly `Shapes in every language` job's `swift` test passes on every run. Non-goals: leaving those shapes out of the sample or their calls out of the script.

## Plan

Found by [#1643](https://github.com/kixel-ai/rust2/pull/1643). Once the job's runner stopped dying, `shapes::nightly::swift` crashed in `_BufOwner.unsafeShare`, which traps when the buffer it shares has no owner:

| Run | Head | Crashed on |
|---|---|---|
| [48954737470](https://github.com/kixel-ai/rust2/actions/runs/48954737470) | `75c21f93` (main) | `pair 537 0`: shape 537, `Object<Bytes>` |
| [48959952774](https://github.com/kixel-ai/rust2/actions/runs/48959952774) | `a93e1a25` | `pair 537 0`, the same |
| [48960458237](https://github.com/kixel-ai/rust2/actions/runs/48960458237) | #1643, shapes in crates of 128 | `held 22 1` of `sampled4`: shape 534, `(Vec<u8>, bool)`, which passed in the other two |

- Both shapes are in the fixed set, so every seed reaches them. That a call passing in one build crashes in another points at `_BufOwner.holds`, which decides by comparing addresses whether a `Data`'s bytes lie in a buffer Rust returned: a copy that happens to land elsewhere takes another path.
- `swift` last passed on 2026-12-07 (`696f2e2d`), and already crashed at `a93e1a25`, so the break lies in `696f2e2d..a93e1a25`: [#1519](https://github.com/kixel-ai/rust2/pull/1519), which changed `ffi/runtime/std.swift`, or [#1527](https://github.com/kixel-ai/rust2/pull/1527) (borrows over lender nodes).
- The gate's shapes hold no aggregate of a byte buffer, which is why `just ci` never saw it.

Steps:

- Reproduce with gate shapes `Object(Bytes)` and `Tuple([Bytes, Bool])` in `gate()` of `ffi/tests/fixtures/shapes.rs`, and bisect the window with them.
- Fix the generated Swift or `std.swift` so a buffer the value holds either keeps the owner it shares or is copied where it has none, decided by what the value is rather than by where its bytes happen to lie, and keep the gate shapes as the regression test.
