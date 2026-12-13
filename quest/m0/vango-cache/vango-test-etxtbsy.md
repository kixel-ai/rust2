# [XS] vango's build tests write a compiler wrapper that a sibling test's fork can hold open

## Goal

`vango`'s `tests/build.rs` wrapper helper (`other-bin/cc`, `vango-test-cc`) writes each script and then runs it through a build, from a test process that other tests share under `vango test` and `cargo test`. A sibling test's thread forking while `fs::write` holds the script open leaves the child a write descriptor until it execs, so the build running the script fails with `ETXTBSY`. The tests pass under such a runner without that race.

## Plan

- Write the script from a child process, as `script` in `vango/crates/vango-shim/tests/shim.rs` does, rather than retrying on `ETXTBSY`; share one helper between the two test crates only if that adds no dependency.

Found in [PR #1713](https://github.com/kixel-ai/rust2/pull/1713).
