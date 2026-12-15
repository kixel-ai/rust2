# [M] Reduce FFI fixture time on Linux ARM64

## Goal

Remove the slow FFI fixture runs on Linux ARM64 while preserving coverage and nextest thresholds.
On `azure-arm`, [the JS extraction PR](https://github.com/kixel-ai/rust2/pull/1853) ran 233 FFI tests in 108 seconds in `just ci`.
Thirteen exceeded 60 seconds, including `api_kotlin` (108 s), `two_exports_share_kotlin_std` (92 s), `api_cpp` (81 s), `api_go` (71 s) and `api_node` (60.35 s).

## Plan

Measure the fixtures alone and alongside the export lane, separating shared build waits from compilation and consumer execution.
Fix the measured bottleneck and compare full-lane times on the same host.

## Hosts

- linux - reproduce on azure-arm (aarch64)

## Related

- [macOS fixture time](/quest/m0/macos-ffi-fixture-time.md) - compare shared build and export costs across hosts
