# [M] rust2-ts fixture tests build inside their timeout

## Goal

`just ci`'s ts lane passes on a loaded host. Its fixture tests no longer time out while
another test holds cargo's lock on the shared build directory.

On [kixel-ai/rust2#1637](https://github.com/kixel-ai/rust2/pull/1637)'s head, two `just ci`
runs had 2 and then 9 of the 60 `rust2-ts-tests::fixtures` tests time out at nextest's 600 s
bound: `share`, `model`, `codec`, `lang::panics`, and others. The host's load average was
about 30. Rerun alone, every one passed in 8–85 s. Each timed-out test spent its time in
`Blocking waiting for file lock on build directory`, or compiling its fixture's
`differential` profile, such as `share-fixture` in 7 min 36 s to 9 min 5 s. That time counts
against the test's own bound, though no test logic has run.

## Plan

- Build every fixture's `differential` binary in one cargo invocation, under `quest gate`,
  in a step every test waits on once, as `ffi`'s tests share `web()` through `TESTS.once`.
  Each test then only runs its binary, and cargo's lock is held once.
- Keep nextest's bounds as they are: the fix takes the build out of the tests' time rather
  than loosening it.
