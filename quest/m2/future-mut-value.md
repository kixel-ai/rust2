# [L] Export a mutable borrow of a value that a future holds

## Goal

rust2-ffi exports an async function or a poll that takes a `&mut` of a value, such as
`async fn read_batch(&mut self, out: &mut Vec<(Timestamp, Bytes, Instant)>, max: usize)`,
in every binding, the browser's included, instead of refusing it with "&mut of a value in a
future". Rust's semantics hold: the future borrows the value exclusively until it
completes or is dropped, and whatever it changed stays changed, a cancelled future's
partial changes included.

## Plan

Today a `&mut` of a value is in and out (`ffi/src/ir.rs`'s `Type::written`): the binding
converts the value into a Rust local for the call and writes it back through an out pointer
when the call returns. A future outlives the call, so `ffi/src/collect.rs` refuses it,
while a `&mut` of an object passes, since an object stays in Rust behind a handle the
runtime borrow-checks and a future holds it as it holds `&mut self`. moq's batch read
([frame delivery](/quest/m2/frame-delivery.md)) takes `&mut Vec<(Timestamp, Bytes, Instant)>`
and waits on this; the maintainer rejected bending moq's API around the exporter with an
object of its own holding the `Vec`.

Recommended: a `&mut` value a future holds crosses as a runtime-owned handle of that value,
which the caller makes once, reuses across calls, and reads by one call returning its
contents as the language's own value. The future borrows it as it borrows an object, so a
read into it allocates nothing once it has grown, and a dropped future leaves its partial
changes, as in Rust. Rejected: moving the value into the future and writing it back on its
last poll, which loses a cancelled future's changes and converts the value both ways on
every call.

Prove it with a differential test against native Rust in the api fixture: a future that
pends after changing the value, then completes or is dropped.

## Related

- [Frame delivery](/quest/m2/frame-delivery.md) - moq's batch read takes a `&mut Vec` and requires this
