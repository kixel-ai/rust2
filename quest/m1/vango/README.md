# [XL] vango: Cargo replacement over stock rustc

## Goal

Replace Cargo with `vango`, a workspace build orchestrator and content-addressed cache driving stock `rustc` directly, cutting fleet-wide agentic dev/test compile CPU across `moq` and `rust2` without forking `rustc` or migrating existing `Cargo.toml` / `Cargo.lock` manifests.

Non-goals: replacing `rustc` itself (tracked in [the rustc fork ledger](/quest/m4/fork.md)), re-implementing crates.io version resolution while `Cargo.lock` exists, or optimizing single-edit wall time at the expense of total CPU time.

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ build `vango` as a Cargo replacement over stock `rustc` in `m2` (with named consumers `moq` and `rust2`), while unparking [the fork ledger](/quest/m4/fork.md) for `rustc`-only changes (rejected: keeping `fork.md` parked; combining a `rustc` fork with `vango` from day one; placing `vango` in `m3` or `m4`).

Why a Cargo replacement rather than another `RUSTC_WRAPPER` (like `mbx`) or waiting upstream:

- **Fleet CPU is the bottleneck**, not just single-edit wall time: parallel agents share host and CI CPUs, and Cargo's build model imposes structural CPU multipliers that wrappers cannot fix.
- **Profile precedence & host/target bugs**: Cargo gives `[profile.dev.package."*"]` higher precedence than `[profile.dev.build-override]`, silently optimizing proc-macros (`syn`, `darling_core`, `usage-derive`, `serde_derive`) whenever a workspace optimizes runtime deps (~20% of cold CPU in the 2026-12-09 spike), and `[profile.dev] panic = "abort"` splits the dependency cache from `[profile.test] panic = "unwind"`.
- **DAG-level proc-macro elision**: `mbx 2.0.0` caches native proc-macro `.so` files locally (418/418 hits on-host), but native `.so` binaries embed host glibc/Nix paths and cannot share across OS/arch hosts, and a wrapper cannot stop Cargo from scheduling `syn`/`quote`/`proc-macro2`/`serde_derive` in the build DAG when an expansion cache hits.
- **Test binary consolidation, runner fusion, & early cutoff**: Cargo links a separate test binary per integration test file (`#1552`), compiles every workspace `lib` and `bin` twice (`lib` + `lib --test`), and lacks semantic early cutoff ([relink](/quest/m3/relink.md)). Folding `swole test` ([kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294)) into `vango test` puts single-binary test linking, duplicate-compile elimination, sandboxing, and cross-host test caching in one DAG instead of maintaining Cargo-wrapper shims alongside `vango`.

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ fold `swole test` (single-binary workspace test linking, custom-allocator auto-isolation, single-threaded `lld`, cached `libdeps_3p.so`, duplicate `lib`/`bin` elimination, and sandboxed test execution) into `vango` rather than building a standalone Cargo-wrapper driver in `rust2` or duplicating test linking in `swole` (rejected: separate `swole test` + `vango` linking layers; standalone `rust2` Cargo wrapper; deferring duplicate `lib`/`bin` elimination).

Decided 2026-12-09 (maintainer, post-PR `#1554` to `#1559` consolidation `/quest-plan`): ✅ promote `vango` from `m2` to `m1`, keep all existing `vango`/`mir-vm`/`rust-lite` quests alive while consolidating overlaps and splitting test linking from ELF splicing/cutoff, and add the highest-leverage speed levers to `vango`: (1) canonical mount-namespace (`unshare -rm`) + XFS reflink seeded incremental across worktrees + Tailscale seed sync, (2) whole-crate dirty-CGU ELF binary splicing on stock stable `rustc` + surgical 1-function `extern_queries` overlay splicing on nightly `rustc-dev`, (3) a 1-day [DioxusLabs/rustd](https://github.com/DioxusLabs/rustd) evaluation spike (unblocking warm-edit testing and auditing MIT/Apache-2.0 `splice.rs` reuse), and (4) cached `3p = LLVM opt-level = 2` + `workspace = LLVM O0/abort` alongside per-test `sancov` bitset `--affected` selection, while deferring macOS-only warm `fork()` + tiny `.dylib` test-host hot-patching to [m3](/quest/m3/vango-macos-warm-host.md) and dropping workspace Cranelift and hybrid native `.so`/JIT inside `mir-vm` (rejected: trimming `proc-macro-elision` or `test-runner` to `m3`; keeping `vango` in `m2`; keeping workspace Cranelift; keeping Linux `dlopen` warm host in `m1`; adding hybrid native `.so`/JIT to `mir-vm`; dropping).

This epic completes when all child quests land and `vango` builds and tests `moq-relay` and `rust2` with measurably lower retired instructions than stock Cargo + `mbx` in [the build-speed benchmark](/bench/build/README.md).

## Related

- [mir-vm: direct MIR VM and safe no-borrowck tier for vango](/quest/m2/mir-vm/README.md) - sibling nightly `rustc_private` epic plugging `vango test --yolo` and `vango test --mir` into `vango`'s DAG
