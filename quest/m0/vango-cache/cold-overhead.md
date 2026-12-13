# [S] Confirm vango-shim's cold builds run within 5% of uncached

## Goal

The median cold-through-shim / uncached wall-time ratio from `bench/build/vango-shim.sh --pairs` is at most 1.05×, with a tight spread, on a quiet or job-controlled run. The script reports each leg's wall and CPU time.

## Plan

Decided 2026-12-13 (maintainer, `/quest-run`): adopt the pre-start advisor's revision in full. The 1.05× median with a tight spread replaces "no longer than uncached", which a loaded host's 0.66–2.03× per-pair spread could neither confirm nor refute. The bench reports wall and CPU.

[kixel-ai/rust2#1754](https://github.com/kixel-ai/rust2/pull/1754) attributed the overhead on a shared 24-core Linux host (load 20–40, `--jobs 8`) and cut what it found:

- Tracing was the dominant cost: with tracing off, the cold build reached 0.94× wall and 0.99× CPU against 1.17× and 1.06× traced (3 pairs each). A cold bench build stops about 490,000 syscalls, 64% of them `readlink` from glibc's `realpath` resolving rustc's crate-search paths component by component, then `access` 11%, `statx` 9%, `openat` 8%, and `newfstatat` 6%. Linux 6.6's synchronous wake-up flag cut a traced syscall's added cost from 6.2–8.5 µs to 3.6–4.8 µs in a microbenchmark, and hashing rather than ordering traced paths, dropping the `ID_VALID` ioctl, and short first memory reads cut it from about 6.0 µs to 4.1 µs for deep paths.
- SQLite's automatic checkpoints ran inside commits, holding the index lock for up to 1.15 s, so lookups stalled for up to 1.4 s (234 waits of 10 ms or more in 3 builds). Checkpoints now run on their own connection: 0 such waits in 3 builds, and the slowest lookup fell from 668 ms to 9 ms.
- The first compiles waited about 400 ms for 500 MB of toolchain libraries to hash; parallel hashing cut the slowest wait to 122 ms.
- The rustc probe, mount probe, and trace probe are not worth more work: a direct toolchain's probe is now memoized under a lock, the mount probe costs about 1.2 ms per incremental workspace unit (15 per build), and the trace probe 0.4 ms per compile. Neither probe can be deferred out of a cold build, where every compile misses, and deferring the mount probe would lose caching on hosts that refuse unprivileged user namespaces.

The end-to-end A/B on that host was inconclusive: over 8 interleaved pairs each, per-pair ratios ranged 0.71–1.29×, and the medians (HEAD 1.045× wall, 1.062× CPU; the PR 1.080× and 1.075×) differ by less than that noise.

If the quiet run still misses the Goal, the remaining lever is tracing's `readlink` stops. Not stopping `readlink` would miss a symlink retargeted between builds when nothing else records it, so it needs a soundness argument before it is a plan.

## Waiting

- Maintainer (PC): on a quiet Linux host (kernel 6.6 or later), run `nix develop --command quest gate bench/build/vango-shim.sh --pairs 10 --jobs 8` and compare its `wall median` line with the Goal; delete this quest if it holds, or rewrite it to the measured gap.
