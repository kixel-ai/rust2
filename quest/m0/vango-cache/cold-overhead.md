# [M] Cut vango-shim's remaining cold-build overhead

## Goal

A cold build through `vango-shim` takes no longer than one without it, measured by `bench/build/vango-shim.sh`.

## Plan

Found in [kixel-ai/rust2#1650](https://github.com/kixel-ai/rust2/pull/1650), which moved output uploads off Cargo's critical path. Over 12 alternating runs on a loaded 32-core host, cold through the shim still took a median 1.11x the uncached wall time (range 0.75x to 1.37x), down from 1.25x (0.95x to 1.32x, 7 runs) before it. Per compile, the shim still spends a median 7 ms before its lookup (rustc's `--print sysroot` probe and the compiler-identity hashing), 2 ms looking up, and 2 ms hashing inputs and having the daemon accept the result, against a 192 ms median rustc run. Each upload's median 19 ms now runs beside later compiles, with the daemon hashing and copying every output through the socket.

A Linux cold profile on 2026-12-12 took 19.09 s uncached and 42.20 s through the shim, with 195 compiler invocations and 496 stored actions. These are elapsed times summed over concurrent operations, so they overlap and do not add up to wall time. The run used temporary timers around each operation in the release shim and daemon.

| Operation | Total seconds |
| --- | ---: |
| rustc sysroot and host probe | 3.45 |
| Compiler identity, including concurrent first hashes | 6.17 |
| Trace capability probe | 0.31 |
| Background fork | 0.07 |
| Traced spawn | 0.61 |
| Servicing seccomp notifications, excluding poll waits | 5.11 |
| Daemon socket reads / staged writes / hashing | 0.49 / 0.57 / 0.11 |
| Sealing blobs including file sync | 18.91 |
| Directory syncs under the index lock | 4.78 |
| SQLite FULL commits under the index lock | 16.70 |

- Keep socket streaming and the detached uploader. The profile gives little reason to change the commit protocol. A separate SQLite WAL reader for observations and a detached C uploader each missed parity in a first trial. Neither result establishes a regression. The daemon now uses WAL NORMAL and skips per-blob syncs. It verifies recovered blobs at first read or deduplication after every restart.
- Memoize the probe only for direct toolchain binaries. A rustup proxy can select a different compiler in each worktree. Keep the compiler programs and linker keyed by content. Revalidate any aggregate identity against the effective sysroot, target, tool, and the directory and entry stamps of both compiler and target libraries.
- Keep traced and untraced keys separate. A persistent success from another process cannot establish that this process can install a filter and inspect a child.

[The drain-time improvement](https://github.com/kixel-ai/rust2/pull/1704#issuecomment-7674038571) reduced median `vangod flush` time from 102.5 ms to 2.1 ms. With `bench/build/vango-shim.sh --pairs 7` on Linux, the median paired cold / uncached ratio went from 1.2608× (range 1.1305–1.5415×) to 1.1720× (range 0.6568–2.0337×). The median remains 17.2% above parity.

Cargo timings from the 21.27 s instrumented build traced the last dependency chain through syn, Tokio, Hyper, reqwest, vango-cache and the vango binary. Native build scripts finished by 9.84 s. The last 4.42 s compile spent 141 ms servicing trace notifications, 11 ms preparing the submission and 2 ms accepting it. Next, measure tracing wakeup delay and compiler CPU contention along that last dependency chain. Attribute the remaining wall time on the critical path before choosing another optimization.
