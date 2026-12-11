# [M] Unified host/target profiles and panic=abort builds in vango

## Goal

`vango` resolves host-tool crates (build scripts, proc-macros, and their macro-only dependency subtrees such as `syn`, `quote`, `proc-macro2`, `darling_core`) with their own profile independent of target wildcard overrides, and provides an opt-in `panic = "abort"` dev/test mode (over nightly `-Z panic-abort-tests` or `RUSTC_BOOTSTRAP`) that shares one abort dependency graph across `build`, `check`, and `test` where the workspace opts in, while preserving the workspace's declared panic strategy by default.

## Plan

Grounded in the 2026-12-09 spike's hardware retired-instruction measurements on `moq`:

- `panic = "abort"` cuts `moq` workspace rebuild instructions by **-17.3%** (`172.57G -> 142.63G`; **-18.4%** with `-C force-unwind-tables=no`) and `moq-net` + `moq-relay` unit test builds by **-21.4%** (`397.24G -> 312.07G`, `-358 MiB` peak RSS) via `-Z panic-abort-tests`, but those are warm and workspace-only figures. [The bench's bare-metal run](/bench/build/README.md#panic-abort-for-dev-and-tests) measures cold `build` at **-7.1%** and cold `test-build` at **+9.0%** (the abort target graph stops sharing builds with the unwind host graph: 768 units against 512), against **-19.8%** on warm `test-edit`; as CI runs them, cold build and run costs **+6.5%** and warm saves **-11.2%**.
- **The abort graph must stay one graph and the failing set is wider than unwinding:** 31 of 6361 `moq` tests fail under `-Z panic-abort-tests`, 8 of them in `test-env`'s child re-run (libtest's subprocess mode breaks it: `the child ran no test named main`), not in unwinding; `kio-macros`' proc-macro lib test cannot link with abort at all ([moq-dev/moq#11316](https://github.com/moq-dev/moq/issues/11316)). The first `bench.yml` dispatch at `main` (the `moq panic-abort` job) gives the CI-runner baseline this quest compares against.
- **Keep default `build`/`run` semantics unchanged**: changing `panic` to `abort` by default alters runtime behavior (e.g., `tokio` catches task panics as `JoinError` and runs drop cleanup during unwind), so `vango` keeps the workspace's declared panic strategy for `build`/`run` unless opted in, and offers `panic = "abort"` specifically for test/dev-abort runs.
- **Stable rustc & unwind-lane dependency closure**: stock `rustc` refuses to link `panic=abort` rlibs into an unwinding test binary and refuses `-C panic=abort` test harnesses on stable without `-Z panic-abort-tests`. Therefore:
  - Scope abort test harnesses to nightly (or explicit `RUSTC_BOOTSTRAP` opt-in).
  - Define any unwind lane at the **test-target** granularity (discovered from failing unwind-dependent tests—including `tokio` `JoinError` panic checks inside dependencies—not just local `#[should_panic]` counts), and measure the **combined** retired instructions of the abort graph plus any unwind-lane dependency closure against Cargo before claiming a net win.
- **Host-tool vs target profiles (measured 2026-12-09 on `moq.pro#5933`):** resolve host-tool crates independently of target `package."*".opt-level` overrides. Pin heavy one-shot derive crates (`serde_derive`, `thiserror-impl`, `darling_core`, `usage-derive`, `clap_derive`, `strum_macros`, etc.) to `opt-level = 0` (`-15.9%` cold retired instructions on `moq.pro`'s `rs/api`, `+0.18%` warm), while allowing hot macro-expansion engines (`syn`, `quote`, `proc-macro2`, `sqlx-macros`) to stay at `opt-level = 1` where measured net-positive on repeated warm rebuilds (`-1.13G` ins / `-0.25s` per warm `rs/api` rebuild over 363 `sqlx::query*!` calls, breaking even in ~156 warm builds under `mbx`).
- **Cached `3p = LLVM opt-level = 2` + `workspace = LLVM opt-level = 0` defaults (preserving explicit per-package overrides):** `moq`'s `test-run` burns `281.6 CPU-s` (`774.5G` ins, 43% of warm CI) running 350 unoptimized third-party dependencies. Because `vango` separates host-tool crates from target third-party deps and caches 3p artifacts across the fleet:
  - Use **LLVM `opt-level = 2`** as the default for cached third-party target deps (preserving `panic` strategy and ABI parity) and **LLVM `opt-level = 0` (`debug = 0` / `line-tables-only`)** as the default for workspace crates, while **always preserving explicit per-package `[profile.dev.package.<name>]` overrides** (such as `opt-level = 3` for `rust2-driver`, `rust2-extract`, `rust2-ffi`, `rust2-ir`, `loom`, `sonora`, `rubato`, and `zlib-rs`) so performance-critical dev tools never regress.
  - Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ drop workspace-only Cranelift (`-Z codegen-backend=cranelift`) rather than spiking it here ([bench/build/README.md](/bench/build/README.md) already measured Cranelift increasing `edit-hub` retired instructions by `+1.1%` and failing 58 `moq` tests on missing unwind and `llvm.x86.sse2.pmulhu.w`, while LLVM `opt-level = 0` + `panic = "abort"` captures ~18 to 21% of compile savings with zero backend divergence; rejected: keeping a workspace-only Cranelift spike).
  - Record combined `test-build`, `test-edit`, and `test-run` retired instructions and pass counts on **both** `moq` and `rust2` (`rust2-ffi` export/test speed included) in [the build-speed benchmark](/bench/build/README.md) before enabling `3p opt-level = 2` by default, comparing directly against [the `panic-abort` baseline](/bench/build/README.md#panic-abort-for-dev-and-tests).

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the vango DAG and profile resolver
