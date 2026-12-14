# [M] C std_ref twins for tuple, Result-error, and future borrows

## Goal

C's `<fn>_ref` twins return a tuple holding borrows, each element naming its own lenders, and a `Result` whose error borrows, as `std_ref`s, and a future's start (`<name>_start`) gets a twin taking its borrows as `std_ref`s, which the future holds until it drops. The order those borrows end in, as a call or a dropped future gives them back, is checked differentially against native Rust in `ffi/fixtures/api`.

Non-goals: any non-C binding's surface (each migrates in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)), and a future that is not `Send` ([non-send](/quest/m1/ffi-refs/non-send.md)).

## Plan

Split out of the finished `references` quest by the maintainer's decision on [PR #1717](https://github.com/kixel-ai/rust2/pull/1717#issuecomment-7674029534), which also put the order borrows end in with the slice that owns it: here, since a tuple's elements and a future's held arguments are the borrows of one call that end apart.

- A tuple's elements each name the lenders their own regions name, as `Function::lenders` does for a whole return; extend the IR so a lender list belongs to each borrow a return holds rather than to the return.
- A `Result` whose error borrows returns its error through `err` as a `std_ref`, as a fallible twin already writes its `Ok` borrow through `out`.
- A future's start twin takes each `&T`/`&mut T` as the sync twin does, and the future holds each loan, exclusively for a `&mut`, across polls until it drops, as an `async fn`'s future owns its arguments today.
- Update `ffi/README.md` and the `surface/` snapshots.
