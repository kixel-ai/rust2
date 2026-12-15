# [L] C std_ref twins for borrowed values through .as_ref() and .as_mut()

## Goal

C's `<fn>_ref` twins take a `&T` of a shared record, a `Copy` scalar holding a borrow, bytes, or a list as a value-node `std_ref`, which a strict `.as_ref()` makes by copying the C value once into a Rust-owned value with a lender node, and a non-container `&mut T` of a value through `.as_mut()`, each differentially tested against native Rust in `ffi/fixtures/api`. Automatic copying stays for sized `Copy + 'static` types only.

Non-goals: any non-C binding's surface (each migrates in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)), a value holding an object handle ([reserve-commit](/quest/m1/ffi-refs/reserve-commit.md)), `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles ([mut-containers](/quest/m1/ffi-rs/mut-containers.md)), and `async`, `Result`, or JNI `&mut self` methods on values ([mut-self-values](/quest/m1/ffi-refs/mut-self-values.md)).

## Plan

Split out of the finished `references` quest by the maintainer's decision on [PR #1717](https://github.com/kixel-ai/rust2/pull/1717#issuecomment-7674029534). The design is round 3 of [ffi-refs](/quest/m1/ffi-refs/README.md):

- `.as_ref()` and `.as_mut()` copy the C value once into a Rust-owned value with a node, reusable across calls, which the caller frees. A returned `Ref` passes on with no copy.
- A `&mut` mutates the Rust-side value with no implicit write-back.
- A `Copy` type holding a borrow is a `Ref`, never copied automatically; automatic copying documents address identity as its one observable difference.
- Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`): ✅ add explicit IR `Copy` and lender facts plus distinct referent identities before implementing so automatic copying for `Copy + 'static` values never conflicts with lending storage to escaping borrows (rejected: implementing automatic copying without IR `Copy`/lender facts and distinct referent identities).
- Build on [PR #1515](https://github.com/kixel-ai/rust2/pull/1515)'s twins and lender nodes and [PR #1666](https://github.com/kixel-ai/rust2/pull/1666)'s lazily made buffer node, whose `<prefix>_buf_as_ref` already makes a `std_bytes_ref` of an owned buffer.
- Update `ffi/README.md`'s `_ref` twins section and the `surface/` snapshots.
