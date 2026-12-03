# [M] C and C++ std headers

## Goal

`std.h` declares the `std_*` C types every export shares (`std_buf`, `std_duration`, ...), and `std.hpp` the C++ runtime from `ffi/runtime/rt.hpp` under the namespace `rs`, since C++ reserves `std`. Each family's header includes them and keeps its functions family-prefixed.

## Plan

- Follow the [epic](/quest/m1/ffi-rs/std-packages/README.md): the package holds only what is the same in every export, frees through the value's owner, and follows the epic's `0.<ABI>` + independent patch versioning and dependency-floor rules.
- The family's generated binding imports it instead of writing the runtime under its prefix, and `ffi/release/package.py` publishes it per the epic.

