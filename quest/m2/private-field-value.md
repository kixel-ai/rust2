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

Decided 2026-11-30 (maintainer, /quest-run,
[#1133](https://github.com/kixel-ai/rust2/pull/1133#issuecomment-7287067908)), for when this
resumes:

- ✅ Allow any number of private fields (rejected: one private field). Their per-target
  offsets from the driver's layout query are reversed below on 2026-12-12.
- ✅ Require a derived `Clone` (rejected: seal without it).
- ✅ A struct with a pub `&mut self` method seals, with the record written back after the
  call (rejected: stay an object).
- ✅ Use the target's own layout for padding (rejected: the opaque value's any-order rule).
- ✅ A `Copy` struct with a private field stays an opaque value (rejected: seal it too).
- ✅ Stronger hiding: TypeScript under a runtime symbol key, Go unexported with conversions
  in the home package (rejected: as shipped).
- ✅ Accept the moq API break (moot while moq's `Frame` has no private field).

Decided 2026-12-12 (maintainer, on [#1133](https://github.com/kixel-ai/rust2/pull/1133)):

- ✅ A binding reads a field-copy method's private field in place only where
  `<prefix>_proven()` holds (rejected: always read in place).
- ✅ TypeScript payload lending shipped in [kixel-ai/rust2#1722](https://github.com/kixel-ai/rust2/pull/1722),
  which makes every TypeScript `Bytes` a `std.Bytes`, record fields included.
- ✅ The glue copies the bytes the `pub` fields leave as one untyped block and never names a
  private field's type. It asserts the struct's size and alignment, each `pub` field's offset
  and size, and the block's size, and refuses no build. The no-padding rule stays for the
  private region, so no uninitialized bytes cross. The README documents the remaining hole, a
  `cfg`-switched, same-size, non-`Copy` private field, beside its other `PROVEN` gaps. This
  reverses the per-target private-field offsets above, since `offset_of!` refuses private
  fields (rejected: refusing the glue where `PROVEN` is false; refusing to seal `cfg`-gated
  fields).
- ✅ `Copy` values inside a sealed record need no derived `Clone`.
- ✅ The draft's minor `Agent:` choices are accepted. Its branch is about 370 commits behind
  `main`, so it is rewritten on `main` rather than rebased when it resumes.

Prove it with a differential test against native Rust in the api fixture: a struct with a
private `Copy` field and a `pub` non-`Copy` one, returned in a `Vec`, passed in a slice,
copied and changed, and read through a field-copy method, in every binding.

## Waiting

- moq-dev/moq: a consumer has a struct crossing with a private field (none needs this while moq's `Frame::created` is `pub`). Kept in `m2` only because draft [PR #1133](https://github.com/kixel-ai/rust2/pull/1133) holds claim branch `quest/m2/private-field-value`; when one appears, resume that draft on `main` with the decisions above, and delete this item.

## Related

- [Frame delivery](/quest/m2/frame-delivery.md) - moq's batch read and write cross `Frame`, which moq made a record instead of needing this
