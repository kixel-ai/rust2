# [L] Spike persistent frontend daemon to break cold rustc floor

## Goal

Evaluate and prototype a persistent frontend daemon for `mir-vm` / `vango` to eliminate the ~0.21 to 0.25G cold one-shot `rustc_driver` startup, `.rmeta` load, and crate re-expansion floor measured in the spike, benchmark same-test edit-to-verdict CPU-seconds and retired instructions on `codec-fixture`, `kla` (serial unit tests), and `moq-net` pure tests against Stage 1 and `cargo test`, and decide whether to adopt the daemon or stop at Stage 1.

## Plan

Settled in [mir-vm epic](/quest/m2/mir-vm/README.md): ✅ Stage 2 is gated behind Stage 1's bytecode VM and benchmarks so we only pay the upkeep cost of a persistent frontend daemon if Stage 1 measurements leave a worthwhile gap on small/medium crates (rejected: building a persistent `ra_ap_*` daemon from day one or in parallel with Stage 1; dropping Stage 2 upfront).

- **Decision gate from Stage 1:** read [the build-speed benchmark report](/bench/build/README.md)'s measured frontend floor vs Stage 1's total same-test edit-to-verdict CPU on `codec-fixture`, `kla`, and `moq-net`.
- **Candidate architectures to prototype and compare:**
  1. **Salsa / `ra_ap_*` incremental daemon:** [the rustd spike](/bench/build/README.md#rustd) (2026-12-10) rules out adopting `DioxusLabs/rustd` itself: it refuses moq-relay (usage-argv's `parsed_values_given`), miscompiles kla's counting `#[global_allocator]` test silently, costs more CPU than warm incremental cargo on rust2-ir, rust2-release, and moq-net's async edit, pins Rust 1.99.0, and carries a rust-analyzer fork whose `fragment.rs` and `home.rs` do not transfer to a rustc frontend. Its numbers are this candidate's evidence: a cold workspace load of 52 to 424 CPU-s, repeated after every refused build at 330 to 450 CPU-s each, a 6.6 GB store, but warm edits of 1.5 to 2.6 CPU-s on kla and moq-net where few tests rerun and a second worktree's first kla build at 2.1 s against 14.6 s. Compare keeping workspace HIR, trait solving, and proc-macro expansion warm in an `ra_ap_*` daemon feeding `driver/vm`'s flat bytecode VM against that load cost and the same class of gaps in a second front end and code generator beside rustc, borrowing only `store.rs`'s pack design if a store is needed.
  2. **Warm persistent `rustc` / proc-macro worker (and surgical 1-fn overlay comparison):** note that empty 1-fn `rustc --emit=obj` startup measured only `11.3 ms` on pinned nightly (`18.2 ms` on stable `1.98.1`), while a 1-fn surgical overlay crate against `libkla.rlib` compiled in `28.5 ms` CPU (24.5x less CPU than incremental `kla`). Compare a warm `rustc` worker against [vango-surgical-overlay](/quest/m3/vango-surgical-overlay.md)'s 1-function overlay before paying for daemon upkeep.
- **Measurement and verdict:**
  - Measure total CPU-seconds (including daemon CPU) and retired instructions on interleaved warm body edits against Stage 1 `driver/vm` (and `vango test --yolo` if landed) and incremental `cargo test`, plus RSS and parity failure count.
  - Record the recommendation in [the build-speed benchmark report](/bench/build/README.md) (and open a maintainer decision if adopting a non-rustc frontend or carrying a daemon adds ongoing maintenance cost).

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Required

- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - provides the bytecode VM, target suites, and Stage 1 baseline measurements that gate this spike

## Related

- [Nightly surgical 1-function overlay splicing in vango](/quest/m3/vango-surgical-overlay.md) - surgical 1-function `rustc_driver` overlay alternative avoiding a second frontend
