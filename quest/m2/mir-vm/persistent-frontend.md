# [L] Spike persistent frontend daemon to break cold rustc floor

## Goal

Evaluate and prototype a persistent frontend daemon for `mir-vm` / `vango` to eliminate the ~0.21 to 0.25G cold one-shot `rustc_driver` startup, `.rmeta` load, and crate re-expansion floor measured in the spike, benchmark same-test edit-to-verdict CPU-seconds and retired instructions on `codec-fixture`, `kla` (serial unit tests), and `moq-net` pure tests against Stage 1 and `cargo test`, and decide whether to adopt the daemon or stop at Stage 1.

## Plan

Settled in [mir-vm epic](/quest/m2/mir-vm/README.md): ✅ Stage 2 is gated behind Stage 1's bytecode VM and benchmarks so we only pay the upkeep cost of a persistent frontend daemon if Stage 1 measurements leave a worthwhile gap on small/medium crates (rejected: building a persistent `ra_ap_*` daemon from day one or in parallel with Stage 1; dropping Stage 2 upfront).

- **Decision gate from Stage 1:** read [the build-speed benchmark report](/bench/build/README.md)'s measured frontend floor vs Stage 1's total same-test edit-to-verdict CPU on `codec-fixture`, `kla`, and `moq-net`.
- **Candidate architectures to prototype and compare:**
  1. **Salsa / `ra_ap_*` incremental daemon:** keep workspace HIR, trait solving, and proc-macro expansion warm in memory across edits, re-lowering only edited functions to MIR and feeding `driver/vm`'s flat bytecode VM. Audit exact parity gaps vs stock `rustc` (const eval, macros, trait resolution, edition 2024 features) on `codec-fixture`, `kla`, and `moq-net`.
  2. **Warm persistent `rustc` / proc-macro worker:** evaluate whether keeping `librustc_driver.so`, sysroot/dependency `.rmeta` mappings, and proc-macro servers resident across edits captures a meaningful slice of the `0.21 to 0.25G` floor without duplicating rustc's typechecker.
- **Measurement and verdict:**
  - Measure total CPU-seconds (including daemon CPU) and retired instructions on interleaved warm body edits against Stage 1 `driver/vm` (and `vango test --yolo` if landed) and incremental `cargo test`, plus RSS and parity failure count.
  - Record the recommendation in [the build-speed benchmark report](/bench/build/README.md) (and open a maintainer decision if adopting a non-rustc frontend or carrying a daemon adds ongoing maintenance cost).

## Required

- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - provides the bytecode VM, target suites, and Stage 1 baseline measurements that gate this spike
