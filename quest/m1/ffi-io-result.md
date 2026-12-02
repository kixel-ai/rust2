# [M] Preserve io::Error across binding result boundaries

## Goal

Callers can inspect a caught Rust I/O error’s kind, optional OS code and display text, then pass the original error back to Rust.

## Plan

The `tail` surface in `ffi/surface/api/web.d.ts` reduces the error to a string while `ffi/fixtures/api` already passes I/O errors as values. Carry the Rust-owned error through each binding’s result path. Compare equal messages with distinct kinds against native Rust, and round-trip an OS error with its raw code intact.

## Closes

- [#1175](https://github.com/kixel-ai/rust2/issues/1175)
