# [M] Reduce macOS compiler fixture time

## Goal

Remove the slow FFI and TypeScript fixture runs on macOS while preserving coverage and nextest thresholds.
On `mini`, [the profile PR](https://github.com/kixel-ai/rust2/pull/1736) ran the FFI suite in 190 seconds with 17 tests over 60 seconds, including `api_go` at 95.5 seconds, `remapped_spans` and five `shapes::gate` tests.

The TypeScript differential fixture `lang::ends` also took 64.9 seconds.

On the same host, [the cancellation PR](https://github.com/kixel-ai/rust2/pull/1758) ran 242 FFI tests in 208 seconds. Fifteen exceeded 60 seconds, including `api_cpp`, `api_go`, `api_go_protocol` and `api_kotlin` over 120 seconds.

## Plan

Measure the fixtures alone and in their lanes (including concurrent FFI export checks) as `just ci` runs them. Separate compilation, export, linking, consumer execution, cache and contention costs, account for the cache upload errors seen on that run, and verify the fix against the full lane.

## Hosts

- macos - reproduce on Apple silicon
