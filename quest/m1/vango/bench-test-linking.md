# [S] Measure unified test linking in the build-speed benchmark

## Goal

[The build-speed benchmark](/bench/build/README.md) reports `test-build`, `test-run`, and `test-edit` retired instructions and CPU time on `moq` for `vango test` with unified test binaries against per-target links.

## Plan

Split from single-binary test linking in [PR #1662](https://github.com/kixel-ai/rust2/pull/1662), which measured only link CPU locally on `moq` (`142b03bd`, 28 test targets): per-target links took 18.0 CPU-s with lld's default threads and 11.8-12.8 CPU-s with `--threads=1`, against 4.2-4.6 CPU-s unified with `--threads=1`.

- Build on the vango-vs-cargo test-build script from [PR #1658](https://github.com/kixel-ai/rust2/pull/1658) (`bench/build/vango.sh`) once it lands, rather than a second harness.
- Record the numbers and the variant in `bench/build/README.md`.

## Hosts

- linux - `bench/build` perf counters and unified ELF test binaries require Linux
