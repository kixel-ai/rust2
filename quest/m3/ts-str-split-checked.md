# [XS] Translate str::split_at_checked

## Goal

Translated callers receive the same optional pair of string slices as native Rust for every UTF-8 byte index.

## Plan

Moved from m2 to m3 on 2026-12-03 (maintainer, in the post-merge re-review): moq calls only the slice `split_at_checked`, so the `str` one waits on the gate like other standalone std gaps (rejected: keeping it in m2 as an exception).

The existing checked split lowering handles slices. Add the `str` method using the string runtime’s byte-boundary semantics. Differentially check zero and end indices, short inputs, multibyte boundaries, and indices inside a code point, including one represented by a UTF-16 surrogate pair.

## Required

- [rust2-wasm](/quest/m2/wasm/README.md) - its gate decides whether translation continues past the model; moq calls only the slice `split_at_checked`

## Closes

- [#1247](https://github.com/kixel-ai/rust2/issues/1247)
