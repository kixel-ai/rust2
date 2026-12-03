# [XS] Translate str::split_at_checked

## Goal

Translated callers receive the same optional pair of string slices as native Rust for every UTF-8 byte index.

## Plan

The existing checked split lowering handles slices. Add the `str` method using the string runtime’s byte-boundary semantics. Differentially check zero and end indices, short inputs, multibyte boundaries, and indices inside a code point, including one represented by a UTF-16 surrogate pair.

## Closes

- [#1247](https://github.com/kixel-ai/rust2/issues/1247)
