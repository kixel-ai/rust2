# [M] Unified host/target profiles and panic=abort builds in vango

## Goal

`vango` resolves host-tool crates (build scripts, proc-macros, and their macro-only dependency subtrees such as `syn`, `quote`, `proc-macro2`, `darling_core`) with their own profile independent of target wildcard overrides, and provides an opt-in `panic = "abort"` dev/test mode (over nightly `-Z panic-abort-tests` or `RUSTC_BOOTSTRAP`) that shares one abort dependency graph across `build`, `check`, and `test` where the workspace opts in, while preserving the workspace's declared panic strategy by default.

## Plan

Grounded in the 2026-12-09 spike's hardware retired-instruction measurements on `moq`:

- `panic = "abort"` cuts `moq` workspace rebuild instructions by **-17.3%** (`172.57G -> 142.63G`; **-18.4%** with `-C force-unwind-tables=no`) and `moq-net` + `moq-relay` unit test builds by **-21.4%** (`397.24G -> 312.07G`, `-358 MiB` peak RSS) via `-Z panic-abort-tests`.
- **Keep default `build`/`run` semantics unchanged**: changing `panic` to `abort` by default alters runtime behavior (e.g., `tokio` catches task panics as `JoinError` and runs drop cleanup during unwind), so `vango` keeps the workspace's declared panic strategy for `build`/`run` unless opted in, and offers `panic = "abort"` specifically for test/dev-abort runs.
- **Stable rustc & unwind-lane dependency closure**: stock `rustc` refuses to link `panic=abort` rlibs into an unwinding test binary and refuses `-C panic=abort` test harnesses on stable without `-Z panic-abort-tests`. Therefore:
  - Scope abort test harnesses to nightly (or explicit `RUSTC_BOOTSTRAP` opt-in).
  - Define any unwind lane at the **test-target** granularity (discovered from failing unwind-dependent tests—including `tokio` `JoinError` panic checks inside dependencies—not just local `#[should_panic]` counts), and measure the **combined** retired instructions of the abort graph plus any unwind-lane dependency closure against Cargo before claiming a net win.
- Host-only crates default to `opt-level = 0` regardless of target `package."*".opt-level`, preventing the ~20% cold CPU regression measured when wildcard target overrides leak into `syn` and proc-macros.

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the vango DAG and profile resolver
- [Bench panic=abort and -Z panic-abort-tests on moq](/quest/m2/rust-lite/bench-panic-abort.md) - establishes the bare-metal build and test-run baseline
