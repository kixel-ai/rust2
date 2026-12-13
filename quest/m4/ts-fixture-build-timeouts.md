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

- Build every fixture's native `differential` binary in a step that runs under `quest gate`
  and finishes before nextest starts, so no build counts against a test's 600 s bound. Each
  test then only reads its finished binary: its `native_for` or `native` step replays from
  the stamp the build left.
- Combine only builds cargo can run as one invocation: the fixtures of the main fixture
  workspace with the same profile flags and no features, in one `cargo build --package ...`.
  Build the rest each in its own invocation, as the tests do today:
  - `model`, `bindgen`, and `encoder`, from their own manifests (`model` with its
    `getrandom` config, `encoder` with its own flags);
  - `share`'s three feature builds (`call`, `pointer`, `unwritten`), each into its own
    `scratch().join("share").join(feature)`, since one invocation would unify their features.
- Keep the list of builds in one function that both the step and the tests read, so the
  step can't leave a fixture out.
- Keep nextest's bounds as they are: the fix takes the build out of the tests' time rather
  than loosening it.
