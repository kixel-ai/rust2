# [S] Fix the nightly jobs that fail in their own setup

## Goal

The Packages job and the three failing dispatch-coverage shards test the code rather than fail on their environment.

## Plan

All from [the Dec 21 run](https://github.com/kixel-ai/rust2/actions/runs/50835384612), and each is independent:

- **Packages:** `vango` cannot create test namespaces, since Ubuntu 24.04 restricts them. Coverage's vango shard already lifts that on its disposable runner (`.github/workflows/nightly.yml:63`). Do the same here.
- **Coverage (ts):** all 72 tests pass, then `sh/coverage.py:135` finds three first processes in the trace instead of one. Find which `clone` the trace lost before relaxing the check, since a lost process hides its reads.
- **Coverage (vango):** `abort_profile_reaches_tests_only_under_cargos_switch` sees `incr=true` from `vango` and `incr=false` from Cargo, only in this job. `CARGO_INCREMENTAL` is not among the variables the fixture clears (`vango/crates/vango/tests/fixture/mod.rs:412`), so check it first.
- **Coverage (ffi):** all 252 tests pass, but something reads eight root files whose diffs skip `ffi` (`.editorconfig`, `.miserc.toml`, `.taplo.toml`, three Markdown files and two mise files). Stop the read if it is a copy of the whole tree. Otherwise add them to the pattern.

## Hosts

- linux - strace and user namespaces

## Related

- [Traced CI dispatch](/quest/m1/vango/traced-ci-dispatch.md) - later replaces the coverage job
- [#2085](https://github.com/kixel-ai/rust2/issues/2085) - the same namespace limit in another Vango test
