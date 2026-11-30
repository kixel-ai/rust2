# [S] Measure making a sealed record by its function against copying one

## Goal

Frame delivery's benchmark times, in every binding, a batch write's frames made each with
`Frame::new`, a call a frame, against copying one frame the language holds and assigning
its `pub` fields, which crosses no call, and plans what closes any gap that call leaves.

## Plan

rust2-ffi crosses a struct with one private field of an opaque value, such as moq-net's
`Frame`, as a sealed record (`ffi/README.md`'s type table): its private field is the
opaque value's bytes, copied with it, which only Rust reads or writes; a language makes
one only through the type's functions or by copying one and assigning its `pub` fields;
and a method that only copies the private field out, as `Frame::arrived` does, reads it in
place where the library runs the body the export read. What remains is the measurement
the original plan asked for: a batch write still makes each frame with `Frame::new`, a call
a frame, unless the caller copies one it already holds.

Add a case to each language's `ffi/moq/bench/export.*` beside `write`: groups of 100 frames
of 100 B, each made by `Frame::new` and then by copying the last frame read and assigning
its `timestamp` and `payload`, the time to make each excluding the write. The copy crosses
no call in any binding, so the gap is `Frame::new`'s call; if it exceeds the batch's gain
per frame that frame delivery measured, plan a quest for what closes it.

## Waiting

- Maintainer: where should the measurement of `Frame::new` per frame against copying a frame and assigning its `pub` fields live, now that `Frame` crosses by value? moq-net has no batch write at the pin, so the case times frame making alone.
  - Fold it into frame delivery (Recommended) - its batch write case is where making each frame costs anything, so it measures the call against the batch it is weighed against; delete this quest and drop frame delivery's `Required` link to it
  - Keep this quest - it lands the case beside `write` now, apart from any batch, and frame delivery stays `Required` on it
  - Measure in the sealed-record PR - it lands before the PR merges, at about a day's bench rounds more

## Related

- [Frame delivery](/quest/m2/frame-delivery.md) - moq's batch read and write cross a `Vec<Frame>` and `&[Frame]`, which this measurement weighs
