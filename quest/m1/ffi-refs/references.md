# [M] C std_ref twins for values, text, and non-Send borrows

## Goal

Extend C's `<fn>_ref` twins, which [PR #1515](https://github.com/kixel-ai/rust2/pull/1515) landed for borrows of `Send` object handles, to every other borrow a signature takes or returns, so each crosses as a `std_ref` naming its lenders, differentially tested against native Rust in `ffi/fixtures/api`. The twins replace C's legacy forms: no borrow kind gains a legacy form, and [remove-legacy-lender](/quest/m1/ffi-refs/remove-legacy-lender.md) deletes the legacy ones and the `_ref` suffix.

Non-goals: any non-C binding's `std_ref` surface (each migrates in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)), `&mut Vec`/`String`/`Bytes` handles (owned by [mut-containers](/quest/m1/ffi-rs/mut-containers.md)), or `#1530` ([mut-self-values](/quest/m1/ffi-refs/mut-self-values.md)).

## Plan

Decided 2026-12-11 (maintainer, [PR #1515](https://github.com/kixel-ai/rust2/pull/1515#issuecomment-7610021807)): C's `std_ref` entry points are `<fn>_ref` twins, and signatures only `std_ref` carries export for C alone, every binding that has not migrated refusing them at their span. Amended 2026-12-12 (maintainer): no legacy support, so the twins replace the legacy forms rather than living beside them, and a twin's name wins a clash with a legacy name ([README.md](/quest/m1/ffi-refs/README.md), which holds the earlier rounds' design too).

[PR #1666](https://github.com/kixel-ai/rust2/pull/1666) gave an owned buffer (`std.Str`'s C form) a lazily made lender node: `<prefix>_buf_as_ref` makes a `std_ref` of it and `<prefix>_str_as_ref` a `std_str_ref` (a `std_ref` checked to be UTF-8 once, as it is made, which every `&str` twin parameter and return now is), and a twin takes each `&str` or `&[u8]` its return borrows as one (but an interned one, which keeps its buffer form), ended by `buf_free` or a move into a call. PR #1515 landed the IR's `Function::lenders` (from the return's regions closed over explicit outlives bounds) and `strict`, `rt::Object::used*`, `rt::ref_bytes`, `<T>_as_ref`/`<T>_as_mut`, std trait twins (`<T>_clone_ref`, ...), and twins taking `&self`, `&mut self`, and top-level `&T`/`&mut T` of a `Send`, non-`Copy`, non-opaque object and returning a borrow of one, a `str`, or a slice. [PR #1717](https://github.com/kixel-ai/rust2/pull/1717) added `Arg::Static` to `lenders`, so an empty list means a return borrowing nothing: a `'static` borrow of an object, a getter of a `&'static` field such as `Folio::dock`, and `static_lone` return a lender-less `std_ref`, while a lifetime an object argument holds (which the export names `'static` though it may be an exclusive lend's) is lent from that argument's handle; it also returns `Option<&T>` as a `std_ref` whose null `ptr` is `None`, and checks the order a twin call drops the values it takes against native Rust. Remaining:

- Take shared records, `Copy` scalars holding a borrow, bytes, and lists as value-node `std_ref`s through a strict `.as_ref()` that copies the C value once into a Rust-owned value with a node, and non-container `&mut` values through `.as_mut()`, per round 3; automatic copying stays for sized `Copy + 'static` types.
- Route `!Send` referents through `_homed` twins (`refable` still requires `Send`); a `!Sync` one already stays on its thread through `Ref::new_local` and one home node per thread for a borrow with no lender (round 4).
- Return tuples holding borrows (each element naming its own lenders) and `Result`s whose error borrows as `std_ref`s, and give futures' starts twins.
- A borrow stored into an argument has no carrier today: `&mut Vec<&'a T>` is refused until mut-containers lands, and an object taking a lifetime is `'static` in every signature, so `Slot<'a>::set(&self, &'a T)` is refused as lending C's borrow for `'static`. Apply the region constraints to every argument's type once either crosses, recording the new lenders and holding them before the call releases its locks.
- Convert a list or record holding handles by the runtime's reserve-then-commit pattern, checking every handle before moving any, so a failed one leaves the live ones usable.
- Prove the order borrows end in differentially against native Rust for C.

## Related

- [remove-legacy-lender](/quest/m1/ffi-refs/remove-legacy-lender.md) - deletes the legacy forms and gives the twins their functions' plain names
