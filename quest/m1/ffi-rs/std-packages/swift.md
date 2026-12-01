# [M] SwiftPM Rust2Std package

## Goal

SwiftPM `Rust2Std` holds `ffi/runtime/rt.swift`'s shared types over a C module of `std.h`'s types alone, and each family's Swift module imports it.

## Plan

- Follow the [epic](/quest/m1/ffi-rs/std-packages/README.md): the package holds only what is the same in every export, frees through the value's owner, and is versioned by `rust2_std::ABI`.
- The family's generated binding imports it instead of writing the runtime under its prefix, and `ffi/release/package.py` publishes it once per ABI number.
- Wrap `ffi/runtime/std.h`, which the C and C++ package already ships as `rust2/std.h`; until then the XCFramework carries a copy beside the family's header.
