# [S] Keep cold bindgen translation within the fixture's test budget

## Goal

The rust2-ts `bindgen` differential test runs without nextest reporting SLOW on a cold
build. Keep both schema versions, the full differential inputs, and the existing timeout.

## Plan

In [the signaling NaN fix](https://github.com/kixel-ai/rust2/pull/1768), the first
schema alone took 199 s on Linux after prebuild. The native glue was ready about three
minutes before the translation. Cargo reported package cache lock waits and mbx abandoned
remote reads. Measure the driver build, dependency preparation, translation and type
check separately on cold and warm runs. Check what the shared cache can reuse and move
any remaining prerequisite builds out of the timed test. Verify focused and full runs.
