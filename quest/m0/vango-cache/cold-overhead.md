# [S] Confirm vango-shim's cold builds run within 5% of uncached

## Goal

On a quiet Linux host, a cold `vango-shim` build's median wall time is at most 1.05× uncached Cargo's, with a tight spread, over alternating pairs from [the shim benchmark](/bench/build/vango-shim.sh) `--pairs`.
Bound the overhead in total CPU time and retired instructions across the whole build, including detached work: the benchmark reports each leg's Cargo wall time, drain time, CPU time, and retired instructions, the last two including detached work and the daemon's.

## Plan

Decided 2026-12-13 (maintainer, /quest-run): Attribute the critical path before optimizing, measuring Cargo, detached work, and the daemon with cgroup CPU and perf counters, Cargo wall time and drain separately, and steady-state cold builds with warm tool memos apart from a toolchain's first build with empty ones.

Decided 2026-12-13 (maintainer, /quest-run): Use the 1.05× quiet-host budget, and retired instructions as the signal under shared load.

Decided 2026-12-13 (maintainer, /quest-run): adopt the pre-start advisor's revision in full: the 1.05× median with a tight spread on a quiet or job-controlled run, a Plan refreshed against HEAD, deleting hot-path costs before adding machinery, and keeping detached uploads from starving foreground lookups.

[kixel-ai/rust2#1754](https://github.com/kixel-ai/rust2/pull/1754) attributed the overhead on a shared 24-core Linux host (load 20–40, `--jobs 8`) and cut what it found:

- Tracing was the dominant cost: with tracing off, the cold build reached 0.94× wall and 0.99× CPU against 1.17× and 1.06× traced (3 pairs each). A cold bench build stops about 490,000 syscalls, 64% of them `readlink` from glibc's `realpath` resolving rustc's crate-search paths component by component, then `access` 11%, `statx` 9%, `openat` 8%, and `newfstatat` 6%. Linux 6.6's synchronous wake-up flag cut a traced syscall's added cost from 6.2–8.5 µs to 3.6–4.8 µs in a microbenchmark, and hashing rather than ordering traced paths, dropping the `ID_VALID` ioctl, and short first memory reads cut it from about 6.0 µs to 4.1 µs for deep paths. Relative paths, which read `/proc/<pid>/cwd`, were 0.2% of stops.
- SQLite's automatic checkpoints ran inside commits, holding the index lock for up to 1.15 s, so lookups stalled for up to 1.4 s (234 waits of 10 ms or more in 3 builds). Checkpoints now run on their own connection: 0 such waits in 3 builds, and the slowest lookup fell from 668 ms to 9 ms. Finished uploads take at most 6 of the daemon's 8 store slots.
- The first compiles waited about 400 ms for 500 MB of toolchain libraries to hash; parallel hashing cut the slowest wait to 122 ms. A direct toolchain's probe is now memoized under `Memo::get`'s lock.
- The mount probe costs about 1.2 ms per incremental workspace unit (15 per build) and the trace probe 0.4 ms per compile. Neither can be deferred out of a cold build, where every compile misses, and deferring the mount probe would lose caching on hosts that refuse unprivileged user namespaces.

End to end on that host, over 8 interleaved pairs per side with warm memos, unscaled retired instructions are a stable signal: each side's per-pair ratios stayed within 0.006× of each other, and the median overhead fell from 1.0558× to 1.0481× uncached, about 14% of the overhead. Wall time fell from a 1.098× median (1.063–1.428×) to 1.064× (1.022–1.076×), and CPU time held at 1.07×. A hybrid CPU's per-type counters run only while a process runs on their type, so perf's default scaling inflated earlier counts by about 40% and made them depend on scheduling; the benchmark now passes `--no-scale`.

If the quiet run still misses the Goal, the remaining lever is tracing's `readlink` stops. Not stopping `readlink` would miss a symlink retargeted between builds when nothing else records it, so it needs a soundness argument before it is a plan.

## Waiting

- Maintainer (PC): on a quiet Linux host (kernel 6.6 or later), run `nix develop .#build-bench --command quest gate bench/build/vango-shim.sh --pairs 10 --jobs 8` and compare its `wall median` line with the Goal; delete this quest if it holds, or rewrite it to the measured gap.
