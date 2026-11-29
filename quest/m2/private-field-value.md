# [L] Cross a struct with private fields by value

## Goal

rust2-ffi exports a struct whose private fields are each an opaque value, such as moq-net's
`Frame` (`pub timestamp`, `pub payload`, and a private `arrived` that is kio's `Instant`), by
value in every binding, the browser's included, instead of as a handle: a `Vec<Frame>`
crosses as a list of values, with no handle made, borrowed, or freed a frame. Rust's
privacy holds: no language reads or writes a private field except through the type's own
`pub` functions.

## Plan

Today such a struct is an object (`ffi/README.md`'s type table): a record needs every field
`pub`, and an opaque value needs the whole type `Copy`, which `Bytes` isn't. So a
`Vec<Frame>` crosses as a handle a frame, which [frame delivery's
measurement](/bench/ffi/README.md#frame-delivery) found pays the call-per-frame ownership a
batch removes.

Recommended: a struct with no `Drop` of its own, not `#[non_exhaustive]`, whose `pub` fields
map and whose private fields are each an opaque value, crosses as a record whose private
fields are opaque bytes, copied with it, which only Rust reads or writes. Its `pub` fields
are the language's own, read and assigned in place, as a record's are. The language makes
one only through the type's functions, such as `Frame::new`, or by copying one it holds
when the type's `Clone` is derived, as `let mut f = g.clone(); f.payload = p;` does in Rust.
A `pub` method whose body only copies a private field out, as `Frame::arrived` does, reads
those bytes in the language without a call, so a batch read needs no call a frame. Rejected:
exposing private fields as the language's own, which breaks Rust's privacy; keeping such a
struct a handle, which costs a batch its gain.

A batch write still makes each frame with `Frame::new`, a call a frame. Measure it in
frame delivery's benchmark against copying one frame and assigning its `pub` fields, and
plan what closes any gap that call leaves.

Prove it with a differential test against native Rust in the api fixture: a struct with a
private `Copy` field and a `pub` non-`Copy` one, returned in a `Vec`, passed in a slice,
copied and changed, and read through a field-copy method, in every binding.

## Related

- [Frame delivery](/quest/m2/frame-delivery.md) - moq's batch read and write cross a `Vec<Frame>` and `&[Frame]` and require this
