# [M] Refresh the moq pin and regenerate its binding surfaces

## Goal

The pinned moq exports `Frame::created` as a public field and the binding callers, snapshots and benchmarks work against that revision.

## Plan

Advance `ffi/justfile`’s `moq_rev` from `1aa86d5e` to a current moq main revision. Regenerate native and web surfaces and adapt tests and benchmark callers to actual API changes. Verify `Frame` crosses as a record. Check the two group batch methods independently before updating frame delivery’s remaining upstream wait.

## Closes

- [#1220](https://github.com/kixel-ai/rust2/issues/1220)
