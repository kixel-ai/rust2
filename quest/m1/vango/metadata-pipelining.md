# [M] Close vango's remaining cold-build wall-time gap

## Goal

Match Cargo's cold test build wall time on moq and rust2 with stock rustc and matched optimization profiles, preserving cache contents and action key semantics.

## Plan

Keep the [maintainer decisions](https://github.com/kixel-ai/rust2/pull/1810#issuecomment-7687014296). The integration test must wait for the binary digest for cache lookup. Macros and `include_bytes!` can read `CARGO_BIN_EXE_*` during compilation. Keep group membership, isolation and key order unchanged.

Use [alternating cold pairs](/bench/build/README.md#cold-test-builds-at-the-same-optimization-level) at dev opt-level 0 with stock rustc. Compare GNU ld and bundled LLD separately. Retain Cargo HTML, Vango JSON and launch tables under `.tmp/vango-bench/cold-pairs/`. Report normal defaults separately because Vango optimizes dependencies for warm runs.

[Jobserver priority](/bench/build/README.md#jobserver-priority-and-test-group-readiness) cut token waits on the path to aws-lc-sys. The wall gap remains. With bundled LLD on rust2, Cargo finished the binary at 15.04 / 15.13 s and Vango at 15.95 / 16.36 s. The required test compile then took another 1.16 / 1.19 s and the link phase 0.55 / 0.61 s. On moq seven singletons can link early, but the longest GNU link still depends on grouping after the last compile.

[Matched compiler timings](/bench/build/README.md#compiler-time-after-the-native-build) found no consistent difference from the native script finish through the binary. Metadata release took under a millisecond for vango-cache. Combining the path scan and digest did not improve replay time. On rust2 the required integration test and final links remain serial. On moq the final link phase remains longer than output processing.

[Grouped link profiles](/bench/build/README.md#inside-the-last-grouped-link) put 86–91% of the GNU final phase in the driver at the median. Two LLD threads saved about 0.5% of cold wall time in isolated replay estimates and regressed two moq pairs. Keep one thread.

Decided 2026-12-17 (afk, /quest-afk): Keep the digest memo, change-time checks and group rules. Repeated moq verification took 0.10–0.15% of wall at the median. [Scheduling barriers](/bench/build/README.md#time-after-the-scheduling-barriers) leave a positive median gap in every matched series even with zero preparation. Stop profiling individual phases. In the grouped link series rust2 needed a 2.565 s LLD or 5.422 s GNU lead at binary completion for parity including command overhead. Its final group depends on the last compile. On moq even immediately known groups could save only a median 1.742 or 2.089 s, and that schedule requires unavailable information.

Repeat ten alternating pairs per corpus and linker on a quiet Linux host with [vango-tail.sh](/bench/build/vango-tail.sh). Report run order, paired wall differences and ratios with spread, both bounds and separate build and daemon CPU and retired instructions. Keep parity open until the matched runs establish it.

**Quiet-host ten-pair status.**

The 2026-12-18 quiet-host `desktop` ten-pair run recorded in [bench/build/README.md](/bench/build/README.md#quiet-host-ten-pair-run-vango-with-clippy-not-matched) ran after `#1961` made Clippy with denied warnings the `vango test` default while a merge had dropped `--no-clippy --allow-warnings` from `vango.sh`, so Vango compiled through `clippy-driver` while Cargo ran stock `rustc`. Those numbers are therefore Vango-with-Clippy measurements and not matched stock-rustc parity evidence. `vango.sh` now restores `--no-clippy --allow-warnings`, drops the removed `--no-fail-fast` flag, and uses `vango explain --json`. Cold-build parity remains open; rerun `vango-tail.sh` on a quiet Linux host for a matched stock-rustc baseline before and after removing the compile-before-link scheduling barrier.
