# [M] Shorten the macOS FFI fixture builds

## Goal

Reduce the time macOS developers wait for the FFI suite's host and Python bindings. Keep the real native comparisons, feature isolation and slow-test thresholds.

## Plan

On [the reference PR](https://github.com/kixel-ai/rust2/pull/1717), `just ci` on Apple silicon took 144 s for `api_exports` and 151 s for `api_free_threaded` even after [the protocol batching change](https://github.com/kixel-ai/rust2/pull/1837). The former inspects symbols in the host library and the latter loads the Python extension. Both use [the same export](/ffi/tests/fixtures.rs) but build separate libraries.

Measure export, lock waits, compilation, linking and caller time separately in focused and full runs. Check which work mbx reuses across the two builds. Remove the measured bottleneck and report cold and warm suite times, verifying that a change to either feature set rebuilds the affected library.

## Hosts

- macos
