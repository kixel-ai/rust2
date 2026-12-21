# [S] Check that proofs over the nightly's std hold on stable

## Goal

A test compares every std function the fixture and moq proofs walked between the pinned nightly and the workspace's stable toolchain, and fails naming each one whose source differs.

Non-goals: checking the std of every consumer's toolchain at export, and comparing generated code.

## Plan

Decided 2026-12-21 (maintainer, `/quest-plan`): ✅ check at each compiler bump (rejected: checking every export, which needs `rust-src` everywhere; documenting the gap only).

The export proves facts from the nightly's std, but libraries build with the crate's own toolchain. `PROVEN` compares the profile, `cfg`s and panic strategy, not the compiler, and `ffi/tests/fixtures.rs` checks that a stable build counts as proven. If std blocked or called back on stable where the nightly's does not, Python could keep the GIL across a wait. No such function is known.

- Record each std `DefId` that `leaf.rs` walks on a successful proof, for the test alone.
- Compare the function's source text in both toolchains' `rust-src`. For one a macro defines, compare the macro's definition too.
- A difference fails unless it is on a reviewed list that holds both texts' hashes and why the facts still hold, so the next change to either asks again.
- Run the api fixture in `just ci`, when a toolchain file or `leaf.rs` changes, and moq's facade nightly.
- Name the compiler as a second gap where `ffi/README.md` calls a config override "the one setting the guard misses".
- See it fail against a copy of `rust-src` with one walked function edited.

## Related

- [Bump the rustc nightly](/quest/m0/nightly-bump.md) - each run answers this test's findings
