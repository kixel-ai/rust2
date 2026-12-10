# [XS] Delete legacy Object::lent, Lender, and Object::lender_local after all bindings migrate

## Goal

Delete the legacy `Object::lent`, `Lender`, and `Object::lender_local` lending path and legacy glue entry points from `ffi/runtime/std/lib.rs` and `rust2-c` once every per-language backend has migrated onto `std_ref` in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md), leaving zero parallel lending paths before ABI 2 cuts to `release`.

Non-goals: changing `std_ref`'s four-word ABI or altering any migrated binding's public API.

## Plan

- Remove `Object::lent`, `Lender`, `Object::lender_local`, and any remaining legacy glue helpers retained for staging in [references.md](/quest/m1/ffi-refs/references.md).
- Confirm `abi.txt`, `ffi/tests/abi.rs`, and differential binding suites across all languages pass with only `std_ref` remaining.

## Required

- [Per-language native surfaces](/quest/m1/ffi-native-surfaces/README.md) - migrates all remaining non-C language backends off legacy `Lender` onto `std_ref`
