# [M] Build Cargo workspaces directly with vango over stock rustc

## Goal

`vango build`, `vango check`, and `vango test` read an existing workspace's `Cargo.toml` and `Cargo.lock`, build an explicit DAG of `rustc`, build-script, and proc-macro actions, and execute stock `rustc` directly backed by [vangod](/quest/m0/vango-cache/daemon-cas.md)'s content-addressed local store, building `moq-relay` and `rust2` cleanly with zero `RUSTC_WRAPPER` bypasses (including `build-script-declarations-pending`).

Non-goals: remote cache sync and `clippy-driver` diagnostic replay (split to [remote-cache-and-clippy](/quest/m1/vango/remote-cache-and-clippy.md)), or forking `rustc`.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ split core workspace DAG + `build.rs` + local cache from remote cache + `clippy-driver` replay so the foundation lands faster and unblocks downstream `vango` quests sooner. Updated 2026-12-10 (maintainer, `/quest-plan` `vango-cache`): ✅ back `vango`'s DAG directly on `vango-cache` / [vangod](/quest/m0/vango-cache/daemon-cas.md) instead of building a second local CAS.

- Read resolved package graphs from `Cargo.lock` + `Cargo.toml` (using `cargo metadata --locked` as a bootstrap adapter until the native manifest reader replaces it) so `moq` and `rust2` need zero manifest changes.
- Own build-script execution inside the same DAG scheduler so `cargo::` directives are captured into action keys directly instead of bypassing the cache (`mbx explain` on `moq-relay` still bypasses `proc-macro2`, `thiserror`, and `anyhow` on `build-script-declarations-pending`).
- Key local content-addressed actions in `vango-cache` on `(profile, resolved features, cfg, panic, --test, emit, driver)` and keep per-unit incremental dirs keyed on `(emit, driver)` on stock `rustc` (dropping those from the incremental dir key only under a split-hash `rustc` from [the rustc fork ledger](/quest/m4/fork.md)).
- Verify build and test parity on `moq-relay` and `kla` against stock Cargo.

## Required

- [Persistent vangod local daemon, refcounted CAS, and in-flight dedup](/quest/m0/vango-cache/daemon-cas.md) - provides the shared `vango-cache` client and local refcounted CAS daemon
