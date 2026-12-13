# [M] Close vango's remaining cold-build wall-time gap

## Goal

Match Cargo's cold test build wall time on moq and rust2 with stock rustc, preserving cache contents and action key semantics.

## Plan

[Metadata pipelining](https://github.com/kixel-ai/rust2/pull/1728) lets library compiles start at a dependency's metadata notice while links wait for transitive completion. A single shared-host run of [the benchmark](/bench/build/README.md#vango-against-cargo) still took 94.1 s against Cargo's 72.3 s on moq and 20.6 s against 16.3 s on rust2.

- Compare alternating cold runs and separate time waiting for the daemon, job tokens and compilers along the critical path before choosing another optimization.
