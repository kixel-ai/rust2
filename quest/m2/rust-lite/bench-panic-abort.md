# [XS] Bench panic=abort and -Z panic-abort-tests on moq

## Goal

[The build-speed benchmark](/bench/build/README.md) gains a `panic-abort` nightly variant (`profile.dev.panic = "abort"`, `-Z panic-abort-tests`, and `profile.test.panic = "abort"`, plus a `-C force-unwind-tables=no` check) on `moq`'s `build`, `edit-leaf`, `edit-hub`, `test-build`, `test-run`, and `test-edit` scenarios, recording bare-metal retired-instruction savings and exact failing-test counts in [its report](/bench/build/README.md).

## Plan

- The 2026-12-09 spike measured **-17.3%** retired instructions on `moq` workspace rebuilds (`172.57G -> 142.63G`, **-18.4%** with `-C force-unwind-tables=no`) and **-21.4%** (`397.24G -> 312.07G`, `-358 MiB` peak RSS) on `moq-net` + `moq-relay` unit tests, with ~30 `#[should_panic]` and ~28 `catch_unwind` sites across `moq`.
- Add the variant to [corpus.toml](/bench/build/corpus.toml) against `nightly` so the bare-metal CI benchmark (`bench.yml`) establishes the reference baseline for [vango profiles](/quest/m2/vango/profiles-and-abort.md) and `moq-dev/moq#11223`.
- Verify `test-run` records only the expected panic-catching test failures (same ~27–30 tests noted in Cranelift's abort run) and no regressions elsewhere.

## Related

- [Unified host/target profiles and panic=abort builds in vango](/quest/m2/vango/profiles-and-abort.md) - consumes this benchmark baseline
