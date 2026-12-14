# [M] Keep Linux FFI fixtures within nextest's slow threshold

## Goal

Run the full FFI suite on shared Linux builders without slow fixtures, preserving
the existing checks and timeouts.

## Plan

In [the bindgen preparation PR](https://github.com/kixel-ai/rust2/pull/1802),
all 255 FFI tests passed on aarch64 Linux, but eight crossed 60 s. The API tests
for Swift, C++, Kotlin and Go, the Go protocol test, the C++ and Go shapes gates
and `two_exports_share_kotlin_std` took 61–88 s. Compare cold and warm focused
runs with the full suite. Separate shared export waits from each language's build
and execution time, then remove the measured bottleneck.
