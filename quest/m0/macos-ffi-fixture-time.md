# [M] Reduce macOS FFI fixture time

## Goal

Remove the slow FFI fixtures from macOS CI without reducing coverage or raising nextest thresholds. On `mini`, [the cancellation PR](https://github.com/kixel-ai/rust2/pull/1758) ran 242 FFI tests in 208 seconds. Fifteen exceeded 60 seconds, including `api_cpp`, `api_go`, `api_go_protocol` and `api_kotlin` over 120 seconds.

## Plan

Measure the full FFI lane alongside the export checks as `just ci` runs them. Separate time waiting for shared builds from export, linking and consumer execution. Fix the dominant cost and compare the same lane before and after.

## Hosts

- macos - reproduce on Apple silicon
