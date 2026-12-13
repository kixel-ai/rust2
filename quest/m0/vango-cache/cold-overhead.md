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

- Keep socket streaming and the detached uploader. The profile gives little reason to change the commit protocol. A separate SQLite WAL reader for observations and a detached C uploader each missed parity in a first trial. Neither result establishes a regression. Trace scheduling and queue waits on the actual critical path before changing durability or concurrency.
- Memoize the probe only for direct toolchain binaries. A rustup proxy can select a different compiler in each worktree. Keep the compiler programs and linker keyed by content. Revalidate any aggregate identity against the effective sysroot, target, tool, and the directory and entry stamps of both compiler and target libraries.
- Keep traced and untraced keys separate. A persistent success from another process cannot establish that this process can install a filter and inspect a child.
