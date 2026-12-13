# [M] Close vango's remaining cold-build wall-time gap

## Goal

Match Cargo's cold test build wall time on moq and rust2 with stock rustc, preserving cache contents and action key semantics.

## Plan

[Metadata pipelining](https://github.com/kixel-ai/rust2/pull/1728) lets library compiles start at a dependency's metadata notice while links wait for transitive completion. On 2026-12-13, merged onto main at `2ab5babf` (after [cold overhead](https://github.com/kixel-ai/rust2/pull/1704)), single runs of [the benchmark](/bench/build/README.md#vango-against-cargo) on a shared 64-CPU host at 1-minute load 9 to 40 measured cold moq at 71.4 s against Cargo's 60.5 s (1.18×) with pipelining, and 63.0 s against Cargo's 74.8 s (0.84×) on main without it. Cold rust2 took 19.4 s against 17.4 s (1.11×) with pipelining. Cargo's own time moved 24% between runs, so these cannot attribute the gap or show whether pipelining helps.

- Profile alternating cold builds, with and without pipelining against Cargo in the same load window, and separate time waiting for the daemon, job tokens and compilers along the critical path before choosing another optimization.
