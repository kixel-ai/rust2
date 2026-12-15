# [M] Close vango's remaining cold-build wall-time gap

## Goal

Match Cargo's cold test build wall time on moq and rust2 with stock rustc and matched optimization profiles, preserving cache contents and action key semantics.

## Plan

[Metadata pipelining](https://github.com/kixel-ai/rust2/pull/1728) lets library compiles start at a dependency's metadata notice while links wait for transitive completion. On 2026-12-13, merged onto main at `2ab5babf` (after [cold overhead](https://github.com/kixel-ai/rust2/pull/1704)), single runs of [the benchmark](/bench/build/README.md#vango-against-cargo) on a shared 64-CPU host at 1-minute load 9 to 40 measured cold moq at 71.4 s against Cargo's 60.5 s (1.18×) with pipelining, and 63.0 s against Cargo's 74.8 s (0.84×) on main without it. Cold rust2 took 19.4 s against 17.4 s (1.11×) with pipelining. Cargo's own time moved 24% between runs, so these cannot attribute the gap or show whether pipelining helps.

On 2026-12-13 from 19:12 to 19:30 UTC, three rounds alternated main (`1268024d`) and pipelining (`62cb4f59`) on one shared 64-CPU Linux host. Each row pairs a cold moq Cargo test build with the following cold vango build. Load was sampled before Cargo, between builds and after vango. Ratios use unrounded wall times.

| Round | Vango | 1-min load, start → switch → end | Cargo s | Vango s | Vango / Cargo |
| ---: | --- | --- | ---: | ---: | ---: |
| 1 | main | 45.14 → 26.57 → 21.12 | 65.1 | 65.5 | 1.007 |
| 1 | pipelined | 21.12 → 26.09 → 19.12 | 66.6 | 62.1 | 0.932 |
| 2 | main | 19.12 → 21.49 → 20.70 | 62.1 | 66.6 | 1.072 |
| 2 | pipelined | 20.70 → 18.52 → 17.92 | 59.9 | 64.7 | 1.081 |
| 3 | main | 17.92 → 38.97 → 52.41 | 70.5 | 84.7 | 1.201 |
| 3 | pipelined | 52.41 → 47.78 → 43.19 | 74.8 | 70.8 | 0.947 |

The median ratio fell from 1.072 on main to 0.947 with pipelining. The pipelined ratio was lower in rounds 1 and 3 and 0.009 higher in round 2. There was no consistent slowdown. Load climbed during main's third pair and fell during the pipelined pair, so these runs cannot establish the size of a speedup.

[Five alternating cold pairs](/bench/build/README.md#cold-test-builds-at-the-same-optimization-level) at dev opt-level 0 gave median vango/Cargo ratios of 1.044 on moq and 1.260 on rust2. Vango was slower in every rust2 pair. Child processes dominate the critical path. Median daemon and token waits together were well below the observed gap.

Follow the [maintainer decisions](https://github.com/kixel-ai/rust2/pull/1810#issuecomment-7687014296) when measuring and narrowing the gap.

- Use `--cold-pairs` for scheduling parity. Report normal defaults separately because vango's [level 1 dependency optimization](https://github.com/kixel-ai/rust2/pull/1726#issuecomment-7675026381) improves warm runs but adds compiler work, including separate host and target builds on moq.
- Keep the binary dependency. Cargo overlapped the vango binary and its `build` integration test by 1.13–1.20 s. Vango needs the binary digest for cache lookup, and macros or `include_bytes!` can read the executable through `CARGO_BIN_EXE_*`. Speculative compilation risks premature reads and wasted work on hits.
- [Parallel test inspection](/bench/build/README.md#test-link-inspection) saved about 49 ms on rust2 and 226 ms on moq in the pre-link phase. Five matched cold pairs still gave median ratios of 1.091 and 1.093 respectively. Moving object inspection into the scheduler could now hide only about 15 and 62 ms on these artifacts. Look for larger independent work on the compiler critical path. Compare the start and finish of the same long-running rustc and build script invocations in both tools before changing more scheduling edges.

[Matched unit timings](/bench/build/README.md#matched-compiler-and-build-script-timings) after hashing launch objects during inspection put moq at 0.993× (0.889–1.071) and rust2 at 1.138× (1.121–1.341). Cargo and Vango spent nearly identical time compiling the vango binary. The required integration-test wait and separate link phase remain. The `aws-lc-sys` build script took longer under Vango in all ten pairs. [Native child traces](/bench/build/README.md#native-children-and-fingerprint-writes) found no lower peak parallelism under Vango. Both scripts returned every borrowed token and still ran at least 20 serial children after the last return. Buffering cut median replay time for the 1.2 MB fingerprint from 230 ms to 14 ms. All ten outputs matched byte for byte. The saving was smaller than whole-build variation.

Five matched GNU ld pairs after buffering gave median Vango/Cargo ratios of 1.228 on rust2 and 1.051 on moq. The script duration difference changed sign on both. On rust2 the required integration test took another 2.15 s after the binary, then links took 2.31 s.

[Serial archives and final links](/bench/build/README.md#serial-archives-and-final-links) on x86-64 showed no extra archive work. The longest GNU links were CPU-bound. Median Vango/Cargo ratios were 1.168 on rust2 and 1.059 on moq. Bundled LLD linked successfully and gave 1.129 and 1.015 respectively. With LLD on rust2, Vango finished its binary at 11.86 s, the dependent test at 12.74 s and spent 0.33 s linking tests. Cargo finished its binary at 11.67 s, after its concurrent test.

Decided 2026-12-15 (afk, /quest-afk): reuse the executable digest when writing the link stamp and launch table. One avoided read measured 35 ms on the largest moq unified link. This cannot close the wall-time gap.

Look for compiler work that can finish earlier on the binary’s dependency chain. On moq, measure which test groups can be proven complete before the last compile without changing isolation, group membership or key order. Keep the binary dependency, compare GNU ld and bundled LLD separately with `--cold-pairs`, and retain Cargo HTML and Vango JSON reports under `.tmp/vango-bench/cold-pairs/`.
