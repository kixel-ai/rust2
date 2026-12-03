# [M] Python rust2_std package

## Goal

`rust2_std` holds `ffi/runtime/rt.py`'s and `native.py`'s shared types. Each family's CPython extension stays its own and returns values of those types.

## Plan

- Follow the [epic](/quest/m1/ffi-rs/std-packages/README.md): the package holds only what is the same in every export, frees through the value's owner, and follows the epic's `0.<ABI>` + independent patch versioning and dependency-floor rules.
- The family's generated binding imports it instead of writing the runtime under its prefix, and `ffi/release/package.py` publishes it per the epic.

