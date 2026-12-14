# [M] Reduce macOS FFI test time under the full CI workload

## Goal

Shorten the FFI suite on Apple silicon while keeping the same binding checks, Loom coverage and nextest thresholds.

## Plan

[Wire integration](https://github.com/kixel-ai/rust2/pull/1712) on mini ran 242 FFI tests in 208 seconds with 18 slow. The C++ API fixture took 141 seconds, Kotlin 122, the Swift shapes gate 65 and Loom's biased readers and writer 61.

Compare focused and full runs with the same cache state. Measure time waiting for shared artifacts versus compiler, consumer and model execution. Check how the C++ fixture's concurrent builds overlap the other languages and export checks. Fix the dominant measured cost and report before and after timings with the commands to reproduce them.

## Hosts

- macos - reproduce the Apple silicon suite on mini
