# vango: Cargo replacement over stock rustc

## Goal

Replace Cargo with `vango`, a workspace build orchestrator and content-addressed cache driving stock `rustc` directly, cutting fleet-wide agentic dev/test compile CPU across `moq` and `rust2` without forking `rustc` or migrating existing `Cargo.toml` / `Cargo.lock` manifests.

Non-goals: replacing `rustc` itself (tracked in [the rustc fork ledger](/quest/m4/fork.md)), linking `rustc_private` into the core stock-`rustc` `vango` binary (nightly `rustc_private` overlays and MIR VM stay in `m2`), or re-implementing crates.io version resolution while `Cargo.lock` exists.

## Plan

`vango` and a slim `vango-shim` share one caching and execution implementation (`vango-cache`/`vangod`) while keeping distinct `-C metadata` and profile defaults: `vango-shim` covers arbitrary/Nix/exotic Cargo workspaces while `vango` focuses on fast DAG execution, test orchestration/verdict caching, foreign-action CAS, traced CI dispatch, and ELF splicing.

Still-binding negative decisions (recorded so later plans do not re-propose them):
- `DioxusLabs/rustd` was dropped after [PR #1575](https://github.com/kixel-ai/rust2/pull/1575) ruled out adopting `rustd` itself (only its ELF splicer was lifted).
- `vango-unwind-lane` was dropped after `moq` rejected `-Z panic-abort-tests` ([moq-dev/moq#11316](https://github.com/moq-dev/moq/issues/11316#issuecomment-7629246162)).
- `vango-overlay-expansion-only`, `vango-mono-bank`, and `vango-tailscale-seeds` were measured and rejected on 2026-12-13 ([bench/build/README.md](/bench/build/README.md)).
- Skipping empty `[[bin]]` test targets was dropped on 2026-12-12 (gain too small; launch table is not shrunk for them).

This epic completes when all child quests land and `vango` builds and tests `moq-relay` and `rust2` with measurably lower retired instructions than stock Cargo + `mbx` in [the build-speed benchmark](/bench/build/README.md).

## Related

- [vango-ecosystem: external Rust workspace parity and benchmarks](/quest/m2/vango-ecosystem/README.md) - Cargo compatibility, CLI/fetch, Hub TLS, `nextest` ergonomics, and pinned `tokio`/`quinn` benchmarks
- [Profile and cut surgical-overlay splice latency, binary bloat, and async edit baseline](/quest/m2/vango-surgical-overlay-bloat.md) - nightly `rustc_private` overlay profiling and async baseline
- [mir-vm: direct MIR VM and safe no-borrowck tier for vango](/quest/m2/mir-vm/README.md) - sibling nightly `rustc_private` epic plugging `vango test --yolo` and `vango test --mir` into `vango`'s DAG
- [ELF splicing in vango](/vango/README.md#splice-body-only-edits) - body-only edits spliced into linked binaries
