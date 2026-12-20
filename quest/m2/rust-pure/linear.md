# [M] Add type-level linear must-consume check to rust2-pure

## Goal

In [rust2-pure](/nightly/driver/pure/README.md), check every normal path in
every checked body for leaks of a struct or enum marked
`#[cfg_attr(rust_pure, rust_pure::linear)]`. The caller must return each
value or move it to a verified consumer. Only a function audited with
`#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "..."))]` can retire
it. Cover tokens both with and without destructors and report violations
at the source span with no runtime cost.

This lets kuic replace `sh/rs/frame-drop.sh` and gives moq-net and rust2-ffi
the same check for handles. Exclude panic cleanup paths in the aborting
build. Leave dynamic container operations to narrow audits.

## Plan

[Maintainer decision](https://github.com/kixel-ai/rust2/pull/2058#issuecomment-7878430400)
after the third review and design advice on 2026-12-19 supersedes the
earlier guidance on destructuring, alias tracking and the MIR hook.

- ✅ Treat a marked root as indivisible. Reject field moves and wildcard
  disposal. Unmarked wrappers can be destructured to consume their linear
  fields. Refuse a marked type with any `Copy` implementation.
- ✅ Widen the borrowed place and its prefixes to all possible variants on
  mutable access, including a shared borrow of interior-mutable storage.
  Drop alias tracking. Taking from a borrowed slot works, while an owned
  slot still needs a by-value drain or a fresh match. Reject indirect writes.
- ✅ Use post-borrowck `mir_promoted` before drop elaboration in place of
  `mir_built`. Borrow the body and its promotions before rustc steals each
  through `mir_drops_elaborated_and_const_checked` or `promoted_mir`.
  Disable incremental compilation so every checked body contributes.

Combine rustc's `MoveData` and `MaybeInitializedPlaces` with monotone enum
facts through aggregates, moves, discriminants and switch edges across
blocks. Ignore imaginary edges and cleanup. Check for live obligations at
overwrites, drops, storage ending and returns. Match MIR operations
exhaustively and refuse unsupported uses, including erasing casts on
projected places, unions, raw writes, coroutine state and assembly.

Solve ownership and mutable access together over fields under
`TypingEnv::post_analysis`. Follow tuples, arrays, closures, recursive ADTs,
boxes and owning phantom fields in non-`Copy` owners. A `Copy` phantom ID is
non-owning. References are non-owning too, but mutable capabilities such as
`Option<&mut T>`, `RefMut`, `IterMut` and `MutexGuard` require checked callees.
Allow ordinary shared borrows, `Ref` and immutable slice iterators.

- Recognize only the exact core definitions of `Try::branch` and
  `FromResidual::from_residual` for `Option` and `Result` with no error
  conversion, `Option` and `Result` unwrapping (`unwrap`, `expect`),
  `Option::take`, `mem::swap` and `mem::replace`. Remove `mem::take` and
  both `as_mut` exceptions. Require an audited helper for dynamic containers
  such as `Vec` and `Box`, including draining them.
- Check local and workspace consumers transitively, including recursive
  functions and concrete `Fn`, `FnMut` and `FnOnce` calls. Refuse unchecked
  generic slots and opaque calls. A closure inside an audited function
  gets neither a verification record nor its parent's audit.
- Encode markers and audits in metadata and persist verified consumer
  hashes beside each workspace crate's metadata. Solve after analysis.
  Diagnose failures in the primary crate, count linear checks and audits
  for `--annotated-only`, and report audit reasons under `--verbose`.
- Exercise the Cargo driver on valid and leaking paths, including
  cross-crate calls, zero-drop tokens, frames with destructors, nested
  capabilities, phantom IDs, recursive owners, projected overwrites and
  erasure, split discriminant switches, promotions and escaped closures.
  Document the audit pattern and replacement for kuic's script.
