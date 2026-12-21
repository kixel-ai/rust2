# [S] Swift's random shapes compile where Rust borrows a collection

## Goal

The nightly Swift shapes test compiles and passes for any seed.

## Plan

[The Dec 21 run](https://github.com/kixel-ai/rust2/actions/runs/50835384612/job/156893201303) (`RUST2_SHAPES_SEED=20261221`) has thousands of errors such as `value of type '[Unicode.Scalar : String]' has no member 'asRef'`, also for arrays, optionals and `RustResult`, and for `asMut`. The driver calls `.asRef()` on any argument the Swift takes as `borrowing Ref<...>` (`borrow` in `ffi/tests/fixtures/shapes.rs`, from [#2011](https://github.com/kixel-ai/rust2/pull/2011)), but native Swift collections have no such method.

- First decide which side is wrong. If a Swift caller has no way to pass such a value, the generator lacks a conversion. If it has one, the driver calls the wrong name.
- Add one shape of each failing kind to the fixed set the merge queue runs.
- Rerun that seed and two fresh ones. The run also reports tuple members and unwrapped optionals, so fix what remains after the first cause.
