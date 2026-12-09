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
- **Test binary consolidation & early cutoff**: Cargo links a separate test binary per integration test file (`#1552`) and still lacks semantic early cutoff ([relink](/quest/m3/relink.md)).
- **Cross-tier lint recomputation**: Cargo hashes `RUSTC_WORKSPACE_WRAPPER` and `CompileMode` separately, so `cargo clippy` recomputes ~90% of the frontend (`11.5s` on `moq-net`, `19.6s` on `moq-relay`) and `lint-targets` double-compiles workspace libraries before tests; `vango` fuses `clippy-driver` directly into dev/test builds with strict per-unit cache keys ([fused tiers](/quest/m2/vango/fused-tiers.md)).

This epic completes when all child quests land and `vango` builds and tests `moq-relay` and `rust2` with measurably lower retired instructions than stock Cargo + `mbx` in [the build-speed benchmark](/bench/build/README.md).
