# [S] Settle the Node addon's last compound-call gap

## Goal

`track.info()`, cloned and disposed, at least matches the previous Node addon (`656f17aab`) without relaxing any safety check, or the maintainer accepts its cost.

Every streaming case already beats that addon, and peak RSS fell to 0.50 GiB. Keep both.

## Plan

Decided 2026-12-21 (maintainer, `/quest-import` in `rust2`): streaming and compound calls at least match the previous addon with the safety rules unchanged. Rejected then: a measurement-only quest, and accepting the CPU regression.

The five trials in [bench/ffi/README.md](/bench/ffi/README.md#against-the-previous-addon) leave these CPU ns short of it:

- `track.info()`, clone and dispose: 899 against 778 (1.16x). Main cost 5,305.
- A write alone: 865 against 823, and 1,167 against 1,113 with a fresh timestamp (1.05x). Looped by itself it is level. The read after it is 1.4x to 2.2x faster.
- `demand.start()`: 196 against main's 176, though the previous addon took 278.

`track.info()` calls back from Rust into `@rust2/std` four times, at about 60 ns each, to read or make the private fields Node-API cannot reach. Reading the id as a property from native code saves nothing: 48 ns with the key at hand, 93 ns with the key fetched from a reference. The previous addon did that work in generated JavaScript around each call, which [#2071](https://github.com/kixel-ai/rust2/pull/2071) removed.

- If accepted, record it in the benchmark README and delete this quest.
- If wrappers are chosen, unwrap and wrap only a call's own receiver, arguments and return in them, leave nested values to the addon, and repeat the trials.

## Waiting

- Maintainer: `track.info()` with a clone and dispose costs 121 ns more than the previous Node addon, though 4,400 ns less than before. Closing that needs generated JavaScript around calls, which [#2071](https://github.com/kixel-ai/rust2/pull/2071) removed. Which gives way?
  - Accept the 121 ns (Recommended) - streaming is up to 2.2x faster than the previous addon, and the modules stay plain re-exports of native functions
  - Generate the wrappers - may match the previous addon, but adds JavaScript to every module and a second place that converts handles

## Closes

- [#2084](https://github.com/kixel-ai/rust2/issues/2084)

## Related

- [Represent nested Result with one active union arm](/quest/m1/ffi-boundary/nested-result.md) - touches `ffi/node` `Result` lowering
