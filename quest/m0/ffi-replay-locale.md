# [XS] Key FFI fixture replay on the effective locale

## Goal

A fixture run after a locale change sees the bytes its process would emit in the new environment.

## Plan

Include `LC_ALL`, `LC_CTYPE` and `LANG` in the inherited inputs in `ffi/tests/fixtures/step.rs`. Exercise the same Kotlin binary and replay directory under C and UTF-8 locales. Compare the second transcript byte for byte with a fresh run, including a non-ASCII character.

## Closes

- [#1245](https://github.com/kixel-ai/rust2/issues/1245)
