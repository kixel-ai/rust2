# [M] Deliver a group's ready frames in one call through every binding

## Goal

A moq caller in any binding language, the browser's included, writes and reads a group's
ready frames in one call each, at most C's per-frame cost over Rust's plus each language's
own value per frame, with contents, order, cancellation, and ownership matching native
Rust's. The [frame benchmark](/bench/ffi/README.md#frame-delivery) times it in every
language beside today's call per frame.

## Plan

[Frame delivery](/bench/ffi/README.md#frame-delivery) measured what limits the frame path
and prototyped a batch call each way in moq-net: 2.5x in C and 1.4 to 3x elsewhere, for 9
to 11 ns a call more than `read_frame` at the live edge. 100x is out of reach on any shape, since moq-net's own write costs
131 ns of Rust's 199 ns a 100 B frame, and no binding change moves that. What remains here
waits for moq-net's group API to have that batch call at the pin.

Decided 2026-11-29 by the coordinator while the maintainer was away, open to the maintainer
at review, on [#1112](https://github.com/kixel-ai/rust2/pull/1112):

- ✅ Tuples: `group::Producer::write_batch(Vec<(Timestamp, Bytes)>)` and
  `group::Consumer::read_batch(max) -> Vec<(Timestamp, Bytes, Instant)>`, a short read that
  returns once one frame is ready, since tuples cross every binding by value, as measured
  (rejected: `Vec<Frame>`, whose private `arrived` makes each frame a handle in every
  binding, so each pays an object's ownership; no batch call, which keeps today's per-frame
  cost). The read carries each frame's `arrived`, which `Frame::arrived` gives a reader to
  judge lateness by and every binding exposes, so a batch loses nothing a frame read has;
  review added it to the prototype's pairs, and it crosses by value as `clock::Instant`.
  `write_batch` validates the whole batch before it publishes any frame, unlike the
  prototype, which commits each 32 frames as it goes: a frame the track refuses, such as a
  mismatched timestamp, fails the call with the group unchanged, and only what fails the
  group frame at a time too (too large for the cache, or held differently by another copy)
  fails it from a batch.

Once it does:

- Add a batch case to each language's `ffi/moq/bench/export.*`, beside `throughput`, with
  a live-edge case reading one frame a call, and check each language's batch against its
  frame-at-a-time read of the same group: contents, order, and an error after the first
  frame of a batch surfacing on the next call; and that a batch write rejected past its first 32
  frames leaves the group as it was, where a frame-at-a-time loop keeps the frames before
  the rejected one.
- Go: lift a returned list's copied buffers without a cgo free each, freeing the list and
  its items in one call, and pin a passed buffer once however many items view it.
- Kotlin: pass and return the batch without the byte codec, as a record return does.

A shared slab for TypeScript's small payload copies is not planned: in V8 it cut the
prototype's batch from 732 to 613 ns a frame, in earlier rounds that alternated the two,
but payloads sharing one `.buffer` are no longer independently owned, so transferring one
to a worker detaches every other, from any batch, and the slab with them.

moq-net's own per-frame write (its lock, `commit`, wakes, the track's `largest`, and a
clock read) is moq's to cut, in its tree.

The browser codec needs nothing here: through rust2-wasm it decodes a frame header within
3 ns of the hand-boundary wasm build, amortized over the 50 to 60 headers a call decodes,
and a call of one group header pays the binding's 76 to 172 ns, which a call per frame
already pays and a batch amortizes.

## Waiting

- moq-dev/moq: moq-net's group API gains `write_batch(Vec<(Timestamp, Bytes)>)` and `read_batch(max) -> Vec<(Timestamp, Bytes, Instant)>`; advance it by running `/quest-plan` in moq-dev/moq on the follow-up https://github.com/kixel-ai/rust2/pull/1112 lists, which files the request there; check that `ffi/justfile`'s `moq_rev` reaches a moq whose `rs/moq-net/src/model/group.rs` has them public.
