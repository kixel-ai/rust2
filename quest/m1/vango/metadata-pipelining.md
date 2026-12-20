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

[Matched cold builds with early isolated links](/bench/build/README.md#matched-cold-builds-with-early-isolated-links) used stock rustc on a shared host on 2026-12-19–20. This does not meet the quiet-host requirement. The moq GNU Cargo median drifted from 54.43 to 41.02 seconds between batches. Three of four median gaps narrowed, but the ranges overlap.

We reverted early isolated links because they left the critical dependencies in place. In every overlap run, the final rust2 group included the last compile and the nine-member moq-crypto group finished last on moq. Its membership still depends on the other captures. Group membership, isolation and launch order matched on both corpora. We compared invocation keys only on a separate three-library fixture, where all eight matched.

Even immediate group readiness with fixed durations left median gaps of 2.86 and 3.54 seconds on rust2 and 1.57 and 2.66 seconds on moq (LLD and GNU respectively). In the overlap batch, Vango including its daemon retired a paired median 6.4% more instructions than Cargo on rust2 and 6.2% more on moq with LLD, versus 3.6% and 2.3% with GNU. Only LLD uses [prelinking](/vango/crates/vango/src/link/prelink.rs), but these measurements do not isolate its cost.

## Waiting

- Maintainer: Shared-host timing varied too much to establish cold-build parity. Should we reserve a quiet Linux window before deciding whether to accept the overhead or broaden the work?
  - Reserve a quiet window (Recommended) - repeat the matched stock-rustc comparison without changing grouping, binary digests or cache keys.
  - Waive the quiet-host requirement and accept the overhead - close the quest without establishing parity.
  - Waive the quiet-host requirement and broaden the investigation - revisit cold prelinking or unified grouping and measure the impact on warm builds and cache keys.
