# [M] Reduce macOS FFI fixture setup time

## Goal

Shorten the macOS FFI suite while keeping the real compilers and native comparisons. [The nightly recipe port](https://github.com/kixel-ai/rust2/pull/1808) saw nextest report `api_cpp` at 84.7 s, `api_cpp_protocol` at 63.4 s, `api_swift` at 60.7 s and `api_swift_protocol` at 67.5 s in the full lane.

## Plan

Measure the [fixture steps](/ffi/tests/fixtures.rs) in isolation and together. Separate waiting for shared exports and build locks from compiling, linking and running each caller. Reuse identical work across the API and protocol tests where the measurements show duplication. Compare cold and warm runs and verify that changes to the runtime, compiler and fixture still invalidate the affected steps.

## Hosts

- macos
