# [M] Shorten the full TypeScript differential test run

## Goal

Reduce the wall time of `just ts test`, including preparation. Preserve every native comparison, input case and timeout.

## Plan

Decided 2026-12-13 (maintainer, /quest-run)

- ✅ Keep [bindgen preparation](https://github.com/kixel-ai/rust2/pull/1802) separate. Include its setup and tests in the total. Focus changes here on shared work and the other slow fixtures. Rejected folding the bindgen fix into this quest so that its setup has a single owner.

[The xtask port](https://github.com/kixel-ai/rust2/pull/1759) saw `bindgen`, `encoder_snapshot`, `lang::ends`, `model`, `stock`, `task` and `flate` cross 60 s on Linux in a 98 s run. After [moving the flate FFI build into preparation](https://github.com/kixel-ai/rust2/pull/1772), a cold focused `flate` run still took 99.4 s, including about 62 s between the type-check and Node stamps.

- Measure cold and warm runs of the whole lane and each slow fixture in isolation. Separate [preparation](/xtask/src/ts.rs), driver and dependency builds, [translation, `tsc` and execution](/nightly/ts/tests/fixtures.rs). Report total wall time alongside phase timings. Moving work before nextest can shorten individual tests without speeding up the full run.
- Measure time waiting on Cargo's package cache and on the [driver and remap locks](/step/src/lib.rs). Check what repeats when nextest assigns a new run ID after preparation. Check whether building the driver binaries up front saves work. Keep separate target directories for concurrent translations because Cargo holds the target lock through the driver's type check.
- Reuse only equivalent work. Respect features, flags, sysroots and toolchains. Keep focused runs narrow and verify that editing a fixture reruns the affected steps while unrelated results remain reusable.
