# [S] Measure rust2-ffi-tests' dev opt-level and set the cheapest

## Goal

The dev `opt-level` of `rust2-ffi-tests`, the package of `rust2-ffi`'s integration tests, is whichever of 3, 1 and 0 makes an edit to those tests plus the merge queue's `ffi` test phase cheapest, with every loom model inside its `.config/nextest.toml` bound, and the root `Cargo.toml`'s comment on its table records the measurement behind it.

## Plan

The root `Cargo.toml` builds `rust2-ffi-tests` at `opt-level = 3`, which the tests had as targets of `rust2-ffi`'s package until [kixel-ai/rust2#1600](https://github.com/kixel-ai/rust2/pull/1600) gave them a package of their own and kept the level to change nothing else. `fixtures` is mostly process orchestration, yet compiling it at 3 is most of a test edit's rebuild; the loom models and `runtime` run `ffi/runtime/std`'s code, and `loom` itself stays at 3 by its own table.

- Per level, 5 alternating trials through `quest gate`: a one-character edit to a string in `ffi/tests/fixtures.rs`, then `cargo test --no-run -v -p rust2-ffi-tests` (CPU and wall time, `mbx analyze`), and the slowest loom model's run time.
- Then `just test --only=ffi` once per level, warm, for the phase's wall time.
- Set the cheapest level whose loom models stay inside their bound; at 0, delete the table.

## Related

- [ffi-dev-opt-level](/quest/m0/ffi-dev-opt-level.md) - the same measurement for `rust2-ffi`'s library
