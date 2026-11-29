# [M] Deliver a group's ready frames a batch at a time through every binding

## Goal

A moq caller in any binding language, the browser's included, writes a group's ready
frames in one call and reads them in two, `read_batch` and `Batch::frames`, at most C's
per-frame cost over Rust's plus each language's own value per frame, with contents, order, cancellation, and ownership matching native
Rust's. The [frame benchmark](/bench/ffi/README.md#frame-delivery) times it in every
language beside today's call per frame.

## Plan

[Frame delivery](/bench/ffi/README.md#frame-delivery) measured what limits the frame path
and prototyped a batch call each way in moq-net: 2.5x in C and 1.4 to 3x elsewhere, for 9
to 11 ns a call more than `read_frame` at the live edge. 100x is out of reach on any shape, since moq-net's own write costs
131 ns of Rust's 199 ns a 100 B frame, and no binding change moves that. What remains here
waits for moq-net's group API to have that batch call at the pin.

Decided 2026-11-29 by the maintainer in the `/quest-run` pick round
([#1112](https://github.com/kixel-ai/rust2/pull/1112#issuecomment-7257969481)), replacing
the shape the coordinator picked under afk:

- ✅ The batch read fills a buffer the caller owns and reuses, so a Rust reader allocates
  nothing per call once it has grown (rejected: a new `Vec` returned each call). A binding
  still gets each batch's frames as a list of its own, from `frames()`.
- ✅ The batch write borrows a slice or an iterator of frames (rejected:
  `write_batch(Vec<(Timestamp, Bytes)>)`).
- ✅ Kept from the earlier pick: a short read that returns once one frame is ready; each
  frame carries its `Timestamp`, payload, and `arrived` instant, all by value; and the
  whole batch is checked before any frame publishes, so a frame the track refuses, such as a
  mismatched timestamp, fails the call with the group unchanged, and only what fails the
  group frame at a time too (too large for the cache, or held differently by another copy)
  fails it from a batch (rejected: `Vec<Frame>`, whose private `arrived` makes each frame a
  handle in every binding; no batch call).

The read takes the decision's "`&mut` the caller reuses" form, since rust2-ffi refuses its
`&mut Vec` form: `read_batch` is async, and a `&mut` of a value held by a future is refused
("&mut of a value in a future"), checked by exporting both against moq `1aa86d5e6`. These
exported cleanly:

```rust
impl group::Consumer {
	pub async fn read_batch(&mut self, out: &mut frame::Batch, max: usize) -> Result<()>;
}
impl group::Producer {
	pub fn write_batch(&mut self, frames: &[(Timestamp, Bytes)]) -> Result<()>;
}
/// Frames a batch read fills, kept by the caller across reads.
impl frame::Batch {
	pub fn new() -> Self;
	pub fn frames(&self) -> &[(Timestamp, Bytes, Instant)];
}
```

Every successful `read_batch` replaces the batch's contents, and with `max > 0` a clean end
of the group leaves it empty, so a caller reading until an empty batch never sees a frame
twice; with `max == 0` it returns at once, empty.

`frame::Batch` is an object, which a future can borrow exclusively, as it borrows the
reader. A binding reads the frames with one more call a batch, `frames()`, whose slice it
gets as a list of its own; that call is untimed. Why a `Batch` exports and a `&mut Vec`
doesn't: rust2-ffi crosses a `Vec` as a value, converted into a Rust `Vec` for the call and
written back through an out pointer when it returns, but a future outlives the call, so
there is nowhere to write it back (`ffi/src/collect.rs`'s "&mut of a value in a future");
an object stays in Rust behind a handle the runtime borrow-checks, so a future holds it as
it holds `&mut self`. [A `&mut` value held by a future](/quest/m2/future-mut-value.md)
plans closing that gap; if it lands before moq adds the batch API, moq takes the `&mut Vec`
form and drops `frame::Batch`.

Once it does:

- Add a batch case to each language's `ffi/moq/bench/export.*`, beside `throughput`, timing
  `read_batch` and `frames()` together, with a live-edge case reading one frame a call, and
  check each language's batch against its frame-at-a-time read of the same group: contents,
  order, an error after the first frame of a batch surfacing on the next call, and a read
  past the group's end into a batch already holding frames leaving it empty; and that a batch write rejected past its first 32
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

- moq-dev/moq: moq-net gains `group::Producer::write_batch(&[(Timestamp, Bytes)])`, `group::Consumer::read_batch(&mut frame::Batch, max)`, and `frame::Batch`, whose `frames()` gives each read frame's `Timestamp`, payload, and `arrived` instant; advance it by running `/quest-plan` in moq-dev/moq on the follow-up https://github.com/kixel-ai/rust2/pull/1112 lists, which files the request there; check that `ffi/justfile`'s `moq_rev` reaches a moq whose `rs/moq-net/src/model/group.rs` has them public.
