# vango: Cargo replacement over stock rustc

## Goal

Replace Cargo with `vango`, a workspace build orchestrator and content-addressed cache driving stock `rustc` directly, cutting fleet-wide agentic dev/test compile CPU across `moq` and `rust2` without forking `rustc` or migrating existing `Cargo.toml` / `Cargo.lock` manifests.

Non-goals: replacing `rustc` itself (tracked in [the rustc fork ledger](/quest/m4/fork.md)), linking `rustc_private` into the core stock-`rustc` `vango` binary (nightly `rustc_private` overlays and MIR VM stay in `m2`), or re-implementing crates.io version resolution while `Cargo.lock` exists.

## Plan

Decided 2026-12-09 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep `vango`'s stock-`rustc` fleet-CPU core in `m1` (`graph-and-cache` + `remote-cache-and-clippy`, `unwind-lane` and `dependency-opt-defaults` (following `profiles-and-abort`, which landed the opt-in abort test mode and host profiles), local canonical-mount `seeded-incremental`, `test-linking`, `test-runner` + `test-sandbox-and-preload` folding in `swole test` per [kixel-ai/swole#294](https://github.com/kixel-ai/swole/issues/294), plus `foreign-actions`, `traced-ci-dispatch`, and `queue-verdict-reuse`; `DioxusLabs/rustd` was dropped after [PR #1575](https://github.com/kixel-ai/rust2/pull/1575) ruled out adopting `rustd` itself).
- ✅ Move speculative, nightly `rustc_private`, and lower-ROI tracks out of `m1/vango/` into `m2` (`vango-elf-splicing`, `vango-surgical-overlay`, `vango-dedup-lib-test`, `vango-proc-macro-elision`, `vango-affected-tests`, and `vango-tailscale-seeds`) so `m1/vango/` keeps a strict stock-`rustc` boundary, does not block [the rustc fork ledger](/quest/m4/fork.md) on research moonshots, and lands proven fleet-CPU wins first (rejected: keeping nightly `rustc_private` moonshots in `m1/vango/`).

Decided 2026-12-12 (maintainer): ✅ drop skipping empty `[[bin]]` test targets, since the gain is too small; the launch table is not shrunk for them (rejected: skipping them in `vango test`).

This epic completes when all child quests land and `vango` builds and tests `moq-relay` and `rust2` with measurably lower retired instructions than stock Cargo + `mbx` in [the build-speed benchmark](/bench/build/README.md).

## Related

- [mir-vm: direct MIR VM and safe no-borrowck tier for vango](/quest/m2/mir-vm/README.md) - sibling nightly `rustc_private` epic plugging `vango test --yolo` and `vango test --mir` into `vango`'s DAG
- [ELF dirty-CGU splicing in vango](/quest/m2/vango-elf-splicing.md) - follow-on body-edit splicing in `m2`
