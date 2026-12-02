# [M] Maven std package

## Goal

A Maven package holds `ffi/runtime/rt.kt` and `types.kt`, and `FastNative.kt` only in raw-source builds, as `ffi/release/package.py` already leaves it out of the AAR built against `android.jar`. Two families' bindings in one app share its classes, and D8 sees one `FastNative`.

## Plan

- Follow the [epic](/quest/m1/ffi-rs/std-packages/README.md): the package holds only what is the same in every export, frees through the value's owner, and follows the epic's `0.<ABI>` + independent patch versioning and dependency-floor rules.
- The family's generated binding imports it instead of writing the runtime under its prefix, and `ffi/release/package.py` publishes it per the epic.

