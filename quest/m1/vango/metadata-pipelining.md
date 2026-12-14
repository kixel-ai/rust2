# [M] Close vango's remaining cold-build wall-time gap

## Goal

Match Cargo's cold test build wall time on moq and rust2 with stock rustc, preserving cache contents and action key semantics.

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

[Cold traces](https://github.com/kixel-ai/rust2/pull/1810) show two different comparisons. Vango's [deliberate dependency optimization default](https://github.com/kixel-ai/rust2/pull/1726#issuecomment-7675026381) adds compiler work, including separate host and target builds on moq. Use [matched profiles](/bench/build/README.md#cold-test-builds-at-the-same-optimization-level) to isolate orchestration costs. Most time on the critical path is in children.

On rust2, Cargo compiles the vango binary alongside its integration tests. Vango waits for the binary because the executable digest contributes to the test compile key. A macro or `include_bytes!` can read the executable via `CARGO_BIN_EXE_*` at compile time. An early compile would need to prove that it observed the right inputs before publishing its result and avoid doing unnecessary work on cache hits.

## Waiting

- Maintainer: Should cold wall-time parity measure the same compiler profiles or the tools' different defaults?
  - Compare matched profiles (Recommended) - preserve the existing warm-run tradeoff and isolate scheduling overhead with `--cold-pairs`.
  - Compare defaults - revisit the settled level 1 policy and measure warm test cost before changing it.
- Maintainer: Should vango attempt speculative integration-test compiles before the package binary is ready? Cargo overlapped 1.13–1.20 s on rust2, but vango cannot look up the compile key until the binary digest is known.
  - Keep the dependency (Recommended) - avoid speculative work on warm hits and preserve compile-time executable reads. Look for overlap elsewhere.
  - Prototype speculation - require evidence that early reads are safe and that warm-hit CPU stays acceptable before shipping.
