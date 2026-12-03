# [M] Measure and trim fat-LTO build time in the binding package matrix

## Goal

The `bindings.yml` wheel-host legs (`apple-darwin` and `windows`) have a measured breakdown of their fat-LTO builds and ship the worthwhile structural cuts so adding [moq-packages](/quest/m1/ffi-rs/moq-packages.md)'s `default` and `all` variants fits safely inside the 120-minute job timeout.

Non-goal: disabling LTO on shipped release libraries without measuring size and speed trade-offs first.

## Plan

[The timing study](https://github.com/kixel-ai/rust2/pull/1243) records per-crate timings for the six builds on each wheel host, the original package matrix wall times, and the [paired crate-type benchmark](https://github.com/kixel-ai/rust2/actions/runs/46945356654). The existing target directory reuses dependencies across the two Python ABIs, C, Dart and JVM. Apple Swift/Go builds at a different deployment floor with line tables, and Windows Go builds for GNU instead of MSVC.

Measure the real `default` and `all` dynamic builds when [moq-packages](/quest/m1/ffi-rs/moq-packages.md) can produce them. Compare the whole Apple and Windows jobs with the 120-minute cap, including packaging and runner setup. Use the per-crate reports to choose further cuts if needed. The current stand-in produces a single feature variant.

## Closes

- [#1203](https://github.com/kixel-ai/rust2/issues/1203)

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - adds `default` and `all` native variants on dynamic targets, directly increasing wheel-host build load
