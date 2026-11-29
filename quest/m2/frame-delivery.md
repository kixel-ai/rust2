# [M] Deliver a group's ready frames in one call through every binding

## Goal

A moq caller in any binding language, the browser's included, writes and reads a group's
ready frames in one call each, at most C's per-frame cost over Rust's plus each language's
own value per frame, with contents, order, cancellation, and ownership matching native
Rust's. The [frame benchmark](/bench/ffi/README.md#frame-delivery) times it in every
language beside today's call per frame.

## Plan

[Frame delivery](/bench/ffi/README.md#frame-delivery) measured what limits the frame path
and prototyped a batch call each way in moq-net: 2.5x in C and 1.5 to 3x elsewhere, with no
cost at the live edge. 100x is out of reach on any shape, since moq-net's own write costs
131 ns of Rust's 199 ns a 100 B frame, and no binding change moves that. What remains here,
once moq-net's group API has a batch call at the pin:

- Add a batch case to each language's `ffi/moq/bench/export.*`, beside `throughput`, with
  a live-edge case reading one frame a call, and check each language's batch against its
  frame-at-a-time read of the same group: contents, order, and an error after the first
  frame of a batch surfacing on the next call.
- Go: lift a returned list's copied buffers without a cgo free each, freeing the list and
  its items in one call, and pin a passed buffer once however many items view it.
- TypeScript: copy a returned list's payloads past 64 B into one `ArrayBuffer`, viewed by
  each item, instead of one each, as V8 gives each its own backing store (732 to 613 ns a
  frame in the prototype). Items of one return then share `.buffer`, as Node's own
  `Buffer` pool shares it; document it beside `rt.Bytes`.
- Kotlin: pass and return the batch without the byte codec, as a record return does.

moq-net's own per-frame write (its lock, `commit`, wakes, the track's `largest`, and a
clock read) is moq's to cut, in its tree.

The browser codec needs nothing here: through rust2-wasm it decodes a frame header within
3 ns of the hand-boundary wasm build, and only a call of one item pays the binding's 76 to
172 ns, which a call per frame already pays and a batch amortizes.

## Waiting

- Maintainer: Which batch frame API should moq-net's group expose? Today a binding pays a
  call, a future, and a returned `Frame` handle per frame; a prototype measured 2.5x in C,
  2x in Go, 1.9x in Kotlin, 3x in Python, and 1.5x in Node for a group of 100 B frames.
  - Tuples (Recommended) - `group::Producer::write_batch(Vec<(Timestamp, Bytes)>)` and `group::Consumer::read_batch(max) -> Vec<(Timestamp, Bytes)>`, a short read that waits only for its first frame; tuples cross every binding by value, as measured
  - `Vec<Frame>` - the natural Rust type, but `Frame`'s private `arrived` makes it a handle in every binding, so each frame still pays an object's ownership (Go about 150 ns, Dart 215, Node 180) and most of the gain is lost
  - No batch call - bindings keep today's per-frame cost, 285 ns a frame in C and 640 to 1,170 elsewhere
- moq-dev/moq: moq-net's group API gains the chosen batch read and write; check that `ffi/justfile`'s `moq_rev` reaches a moq whose `rs/moq-net/src/model/group.rs` has them public.
