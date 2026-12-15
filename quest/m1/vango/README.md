# vango: Cargo replacement over stock rustc

## Goal

Replace Cargo with `vango`, a workspace build orchestrator and content-addressed cache driving stock `rustc` directly, cutting fleet-wide agentic dev/test compile CPU across `moq` and `rust2` without forking `rustc` or migrating existing `Cargo.toml` / `Cargo.lock` manifests.

Non-goals: replacing `rustc` itself (tracked in [the rustc fork ledger](/quest/m4/fork.md)), linking `rustc_private` into the core stock-`rustc` `vango` binary (nightly `rustc_private` overlays and MIR VM stay in `m2`), or re-implementing crates.io version resolution while `Cargo.lock` exists.

## Plan

`vango` and a slim `vango-shim` share one canonical caching and execution core (`vango-cache`/`vangod`): `vango-shim` covers arbitrary/Nix/exotic Cargo workspaces while `vango` focuses on fast DAG execution, test orchestration/verdict caching, foreign-action CAS, traced CI dispatch, and ELF splicing.

This epic completes when all child quests land and `vango` builds and tests `moq-relay` and `rust2` with measurably lower retired instructions than stock Cargo + `mbx` in [the build-speed benchmark](/bench/build/README.md).

## Related

- [vango-ecosystem: external Rust workspace parity and benchmarks](/quest/m2/vango-ecosystem/README.md) - Cargo compatibility, CLI/fetch, Hub TLS, `nextest` ergonomics, and pinned `tokio`/`quinn` benchmarks
- [Eliminate surgical-overlay binary bloat in vango-driver](/quest/m2/vango-surgical-overlay-bloat.md) - nightly `rustc_private` overlay bloat fix
- [mir-vm: direct MIR VM and safe no-borrowck tier for vango](/quest/m2/mir-vm/README.md) - sibling nightly `rustc_private` epic plugging `vango test --yolo` and `vango test --mir` into `vango`'s DAG
- [ELF splicing in vango](/vango/README.md#splice-body-only-edits) - body-only edits spliced into linked binaries
