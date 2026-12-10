# [L] Spike persistent frontend daemon to break cold rustc floor

## Goal

Evaluate and prototype a persistent frontend daemon for `mir-vm` / `vango` to eliminate the ~0.21 to 0.25G cold one-shot `rustc_driver` startup, `.rmeta` load, and crate re-expansion floor measured in the spike, benchmark same-test edit-to-verdict CPU-seconds and retired instructions on `codec-fixture`, `kla` (serial unit tests), and `moq-net` pure tests against Stage 1 and `cargo test`, and decide whether to adopt the daemon or stop at Stage 1.

## Plan

Settled in [mir-vm epic](/quest/m2/mir-vm/README.md): ✅ Stage 2 is gated behind Stage 1's bytecode VM and benchmarks so we only pay the upkeep cost of a persistent frontend daemon if Stage 1 measurements leave a worthwhile gap on small/medium crates (rejected: building a persistent `ra_ap_*` daemon from day one or in parallel with Stage 1; dropping Stage 2 upfront).

- **Decision gate from Stage 1:** read [the build-speed benchmark report](/bench/build/README.md)'s measured frontend floor vs Stage 1's total same-test edit-to-verdict CPU on `codec-fixture`, `kla`, and `moq-net`.
- **Candidate architectures to prototype and compare:**
  1. **Salsa / `ra_ap_*` incremental daemon (informed by [rustd-spike](/quest/m1/vango/rustd-spike.md)):** consume the empirical `DioxusLabs/rustd` evaluation on `moq-relay`, `kla`, and `rust2` before writing a new `ra_ap_*` daemon from scratch. Compare reusing `rustd`'s persistent cross-worktree Salsa database + per-function cache against keeping workspace HIR, trait solving, and proc-macro expansion warm in memory to feed `driver/vm`'s flat bytecode VM.
  2. **Warm persistent `rustc` / proc-macro worker (and surgical 1-fn overlay comparison):** note that empty 1-fn `rustc --emit=obj` startup measured only `11.3 ms` on pinned nightly (`18.2 ms` on stable `1.98.1`), while a 1-fn surgical overlay crate against `libkla.rlib` compiled in `28.5 ms` CPU (24.5x less CPU than incremental `kla`). Compare a warm `rustc` worker against [elf-splicing](/quest/m2/vango-elf-splicing.md)'s surgical 1-function overlay before paying for daemon upkeep.
- **Measurement and verdict:**
  - Measure total CPU-seconds (including daemon CPU) and retired instructions on interleaved warm body edits against Stage 1 `driver/vm` (and `vango test --yolo` if landed) and incremental `cargo test`, plus RSS and parity failure count.
  - Record the recommendation in [the build-speed benchmark report](/bench/build/README.md) (and open a maintainer decision if adopting a non-rustc frontend or carrying a daemon adds ongoing maintenance cost).

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Required

- [Spike DioxusLabs/rustd on moq-relay, kla, and rust2](/quest/m1/vango/rustd-spike.md) - evaluates an existing open-source `ra_ap_*` per-function daemon before building one here
- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - provides the bytecode VM, target suites, and Stage 1 baseline measurements that gate this spike

## Related

- [Nightly surgical 1-function overlay splicing in vango](/quest/m2/vango-surgical-overlay.md) - surgical 1-function `rustc_driver` overlay alternative avoiding a second frontend
