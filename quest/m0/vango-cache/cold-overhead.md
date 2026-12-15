# [S] Cut vango-shim's cold wall time from 1.76× to at most 1.05× uncached

## Goal

On a quiet Linux host, a cold `vango-shim` build's median wall time is at most 1.05× uncached Cargo's, with a tight spread, over alternating pairs from [the shim benchmark](/bench/build/vango-shim.sh) `--pairs`.
Bound the overhead in total CPU time and retired instructions across the whole build, including detached work: the benchmark reports each leg's Cargo wall time, drain time, CPU time, and retired instructions, the last two including detached work and the daemon's.

## Plan

Every quiet-host pair exceeded the 1.05× budget. The median of `cold wall − 1.05 × uncached wall` was **11.83 s**. Investigate lost parallelism alongside the extra CPU work. Median busy cores (total CPU divided by wall plus drain per leg) fell from 6.23 uncached to 4.13 cold. Median drain was only 1.9 ms uncached and 1.7 ms cold. Daemon CPU rose from 0.034 s to 1.476 s.

On [the measured revision](https://github.com/kixel-ai/rust2/commit/1efc6ff5a49a14181b1977f71a2e9829ac6578f8), `desktop` ran `nix develop .#build-bench --command quest gate bench/build/vango-shim.sh --pairs 10 --jobs 8` on 2026-12-14 (Intel Core Ultra 7 270K Plus, 24 cores, x86_64 Linux 7.0.0-44-generic). Load averages went from 0.92 / 0.74 / 0.86 to 6.28 / 5.63 / 3.41 including the benchmark. After one warmup, ten alternating pairs used warm tool memos and a clean target, store and daemon per leg. No leg had a cache hit. Each cold leg stored 535 actions and 289 blobs. Ratios pair cold with uncached before taking medians.

| Measure | Uncached median | Cold median | Median ratio | Middle 50% | Range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Cargo wall | 16.85 s | 29.54 s | 1.7564× | 1.7024–1.7602× | 1.6798–1.7976× |
| Total CPU | 104.91 s | 121.81 s | 1.1615× | 1.1595–1.1657× | 1.1558–1.1682× |
| Retired instructions | 815.81 G | 920.60 G | 1.1284× | 1.1283–1.1285× | 1.1271–1.1285× |

Wall ratios were similar in both orders (1.7594× median with Cargo first, 1.7553× with the shim first).

1. Locate the critical path on desktop. Add `--timings` to the benchmark's Cargo build and `context-switches` to build-side perf events. Save each leg's `target/cargo-timings/cargo-timing.html` and `build.perf` before the next leg. On [shared ARM Linux](https://github.com/kixel-ai/rust2/commit/abeaffbd7e3ed8bf08c9b93b86082b11440e2ed0) the ten-pair wall median was 2.3096×. In a separate diagnostic pair, the `aws-lc-sys` build script took 33.26 s cold versus 8.81 s uncached and the `vango-cache` library took 11.50 s versus 2.32 s. Check whether those units still dominate here.
2. Separate time the script's C compiler children spend waiting on their shared trace supervisor from compilation, lookups and publishing. Aggregate switch counts cannot assign blame. [Earlier work](https://github.com/kixel-ai/rust2/pull/1754) identified tracing as the main cost and moved SQLite checkpoints off the lookup path. Remove measured hot-path work first. Preserve symlink tracking (`readlinkat` on ARM64, both `readlink` and `readlinkat` on x86_64) and keep detached uploads from starving foreground lookups.
3. Compare both versions on the same quiet host and workload with the command above, reporting the paired spread and whole-build counters. Measure first builds separately with `--empty-memos`. Use retired instructions under shared load and keep the quiet-host wall target as the prerequisite for [fleet comparison](/quest/m0/vango-cache/parity-and-cutover.md).
