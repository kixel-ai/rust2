# [M] Reduce cold translation time in the TS differential tests

## Goal

Shorten the TS fixture lane while preserving all native comparisons. After native prebuild, [the xtask port](https://github.com/kixel-ai/rust2/pull/1759) saw six tests besides `flate` cross 60 s on Linux in a 98 s run. They were `bindgen`, `encoder_snapshot`, `lang::ends`, `model`, `stock` and `task`. With the FFI build [moved to preparation](https://github.com/kixel-ai/rust2/pull/1772), a cold focused `flate` still took 99.4 s, including about 62 s between the type-check and Node stamps.

## Plan

Measure [fixture steps](/nightly/ts/tests/fixtures.rs) separately for translation, type checking and execution in the full lane and in isolation. Trace repeated dependency builds and time waiting for shared targets. Reuse identical work without sharing outputs across different features, sysroots or toolchains. Check cold and warm timings and that editing a fixture still invalidates the right steps.
