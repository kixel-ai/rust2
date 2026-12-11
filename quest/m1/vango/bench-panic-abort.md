# [XS] Bench panic=abort and -Z panic-abort-tests on moq

## Goal

[The build-speed benchmark](/bench/build/README.md) gains a `panic-abort` nightly variant (`profile.dev.panic = "abort"`, `-Z panic-abort-tests`, and `profile.test.panic = "abort"`, plus a `-C force-unwind-tables=no` check) wired into `.github/workflows/bench.yml` on `moq`'s `build`, `edit-leaf`, `edit-hub`, `test-build`, `test-run`, and `test-edit` scenarios, recording bare-metal retired-instruction savings (for both build and `test-run`) and exact failing-test counts in [its report](/bench/build/README.md).

## Plan

- The 2026-12-09 spike measured **-17.3%** retired instructions on `moq` workspace rebuilds (`172.57G -> 142.63G`, **-18.4%** with `-C force-unwind-tables=no`) and **-21.4%** (`397.24G -> 312.07G`, `-358 MiB` peak RSS) on `moq-net` + `moq-relay` unit tests.
- Add the variant to [corpus.toml](/bench/build/corpus.toml) against `nightly` and select `--variant panic-abort` in `.github/workflows/bench.yml` so bare-metal CI tracks ongoing regressions alongside [vango profiles](/quest/m1/vango/profiles-and-abort.md) and `moq-dev/moq#11223`.
- Account for `-Z panic-abort-tests` runtime semantics: `libtest` runs `#[should_panic]` tests in subprocesses so they pass, while tests that depend on unwinding (`catch_unwind`, panics observed as `tokio::task::JoinError`) fail. Report `test-run` instructions beside `test-build` and `test-edit` so any extra subprocess-spawn CPU is weighed against the build savings, and verify failures are limited to unwinding-dependent tests.

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Related

- [Unified host/target profiles and panic=abort builds in vango](/quest/m1/vango/profiles-and-abort.md) - consumes this benchmark baseline
