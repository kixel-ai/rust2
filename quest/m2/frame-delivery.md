# [M] Deliver a group's ready frames a batch at a time through every binding

## Goal

A moq caller in any binding language, the browser's included, writes a group's ready
frames in one call and reads them a batch a call, `read_batch` into a `Vec` the caller
reuses, at most C's per-frame cost over Rust's plus each language's own value per frame, with contents, order, cancellation, and ownership matching native
Rust's. The [frame benchmark](/bench/ffi/README.md#frame-delivery) times it in every
language beside today's call per frame.

## Plan

Decided 2026-12-18 (advisor, /quest-run): once [mutable containers](/quest/m1/ffi-rs/mut-containers.md)
lands, if the exporter's `moq_rev` in [moq.toml](/moq.toml) (currently [ad55afde](https://github.com/moq-dev/moq/commit/ad55afde10fea23363751fe1b1426b4db38b6864))
does not already include [moq's batch API](https://github.com/moq-dev/moq/pull/11927), land
the shared `moq_rev` pin bump and its 8-language surface/caller updates in a separate
standalone PR first (leaving the model fixture and build benchmark pins independent). Verify
`group::Producer::write_batch` and the async wrapper `group::Consumer::read_batch` at that
pin, then implement the frame-delivery benchmarks, differential tests, and Go/Kotlin
optimizations in a follow-up PR.

[Frame delivery](/bench/ffi/README.md#frame-delivery) measured what limits the frame path
and prototyped a batch call each way in moq-net: 2.5x in C and 1.4 to 3x elsewhere, for 9
to 11 ns a call more than `read_frame` at the live edge. No measured shape nears 100x: moq-net's own write costs 131 ns of Rust's
199 ns a 100 B frame, a batch 107 ns a frame, and even packing a group into one frame, the
fastest shape measured, costs 30 ns in Rust, under 10x below C's 285 ns frame at a time.

Decided 2026-11-29 by the maintainer in the `/quest-run` pick round
([#1112](https://github.com/kixel-ai/rust2/pull/1112#issuecomment-7257969481)), replacing
the shape the coordinator picked under afk:

- ✅ The batch read fills a buffer the caller owns and reuses, so a Rust reader allocates
  nothing per call once it has grown (rejected: a new `Vec` returned each call).
- ✅ The batch write borrows a slice or an iterator of frames (rejected:
  `write_batch(Vec<(Timestamp, Bytes)>)`).
- ✅ Kept from the earlier pick: a short read that returns once one frame is ready; each
  frame carries its `Timestamp`, payload, and `created` instant; and the
  whole batch is checked before any frame publishes, so a frame the track refuses, such as a
  mismatched timestamp, fails the call with the group unchanged, and only what fails the
  group frame at a time too (too large for the cache, or held differently by another copy)
  fails it from a batch (rejected: no batch call).

Decided the same day by the maintainer
([#1112](https://github.com/kixel-ai/rust2/pull/1112#issuecomment-7260183408)): the read
takes the `&mut Vec` form, and rust2-ffi learns to export it rather than moq's API bending
around the exporter (rejected: a `frame::Batch` object holding the `Vec`, which exports
today; either form counting at the pin). rust2-ffi refuses it today, since `read_batch` is
async and a `&mut` of a value held by a future is refused ("&mut of a value in a future"),
checked by exporting it against moq `1aa86d5e6`; [mutable containers](/quest/m1/ffi-rs/mut-containers.md)
closes that gap (replacing the retired `quest/m2/future-mut-value.md`).

Decided the same day by the maintainer
([#1112](https://github.com/kixel-ai/rust2/pull/1112#issuecomment-7260737043)): the batch
carries moq's own `Frame`, not tuples, and if `Frame` crossing as a handle costs the
measured gain, the exporter fixes that (rejected: `(Timestamp, Bytes, Instant)` and
`(Timestamp, Bytes)` tuples). At `1aa86d5e6`, the private `arrived` field required a
handle per frame. moq renamed it `created` and made it public, so the current pin
exports `Frame` as a record. [Timestamp rename](https://github.com/moq-dev/moq/pull/9967)
[Public field](https://github.com/moq-dev/moq/pull/10034)

The maintainer chose the following signatures.

```rust
impl group::Consumer {
	pub async fn read_batch(&mut self, out: &mut Vec<Frame>, max: usize) -> Result<()>;
}
impl group::Producer {
	pub fn write_batch(&mut self, frames: &[Frame]) -> Result<()>;
}
```

`read_batch` clears the `Vec` before it first waits and fills it with what it reads, so a
call that succeeds holds only that batch's frames, and one that fails, or is cancelled once
it has returned pending, leaves it empty (a future dropped before its first poll never
runs, so the `Vec` keeps what it held); with `max > 0` a clean end of the group leaves it empty, so a caller
reading until an empty `Vec` never sees a frame twice; with `max == 0` it returns at once,
empty.

`write_batch` stamps each frame's `created` with the clock as it enters the group, as
`write_frame` stamps the frame it makes, whatever the caller's `Frame` held.

Once rust2-ffi exports the pinned API's `&mut Vec<Frame>`:

- Add a batch case to each language's `ffi/moq/bench/export.*`, beside `throughput`, timing
  `read_batch` and the binding's read of the reused `Vec`'s frames together, at 100 B,
  64 KiB, and 1 MiB payloads, with a live-edge case reading one frame a call and a
  suspended case whose read waits for the write's wake.
- Check each language's batch against native Rust's `read_batch` and `write_batch` on the
  same group: contents, order, an error after the first frame of a batch surfacing on the
  next call, and a read past the group's end, a failed read, or one polled to pending and
  then cancelled into a `Vec` already holding frames leaving it empty; and that a batch
  write rejected past its first 32 frames leaves the group as it was, where a
  frame-at-a-time loop keeps the frames before the rejected one.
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

## Required

- [Cross a mutable container as a reusable rs.Vec, rs.String, or rs.BytesMut handle](/quest/m1/ffi-rs/mut-containers.md) - rust2-ffi exports `read_batch`'s `&mut Vec`, which a future holds
