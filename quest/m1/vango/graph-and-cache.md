# [M] Build Cargo workspaces directly with vango over stock rustc

## Goal

`vango build`, `vango check`, and `vango test` read an existing workspace's `Cargo.toml` and `Cargo.lock`, build an explicit DAG of `rustc`, build-script, and proc-macro actions, and execute stock `rustc` directly with a built-in content-addressed local cache, building `moq-relay` and `rust2` cleanly with zero `RUSTC_WRAPPER` bypasses (including `build-script-declarations-pending`).

Non-goals: remote cache sync and `clippy-driver` diagnostic replay (split to [remote-cache-and-clippy](/quest/m1/vango/remote-cache-and-clippy.md)), or forking `rustc`.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ split core workspace DAG + `build.rs` + local cache from remote `mbx` cache + `clippy-driver` replay so the foundation lands faster and unblocks downstream `vango` quests sooner.

- Read resolved package graphs from `Cargo.lock` + `Cargo.toml` (using `cargo metadata --locked` as a bootstrap adapter until the native manifest reader replaces it) so `moq` and `rust2` need zero manifest changes.
- Own build-script execution inside the same DAG scheduler so `cargo::` directives are captured into action keys directly instead of bypassing the cache (`mbx explain` on `moq-relay` still bypasses `proc-macro2`, `thiserror`, and `anyhow` on `build-script-declarations-pending`).
- Key local content-addressed actions on `(profile, resolved features, cfg, panic, --test, emit, driver)` and keep per-unit incremental dirs keyed on `(emit, driver)` on stock `rustc` (dropping those from the incremental dir key only under a split-hash `rustc` from [the rustc fork ledger](/quest/m4/fork.md)).
- Verify build and test parity on `moq-relay` and `kla` against stock Cargo.
