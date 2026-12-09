# [L] Build Cargo workspaces directly with vango over stock rustc

## Goal

`vango build`, `vango check`, and `vango test` read an existing workspace's `Cargo.toml` and `Cargo.lock`, build an explicit DAG of `rustc`, build-script, and proc-macro actions, and execute stock `rustc` directly with a built-in content-addressed local and remote cache—building `moq-relay` and `rust2` cleanly with zero `RUSTC_WRAPPER` bypasses (including `build-script-declarations-pending`).

## Plan

- Start by reading resolved package graphs from `Cargo.lock` + `Cargo.toml` (or `cargo metadata --locked` as a bootstrap adapter until the native manifest reader replaces it) so `moq` and `rust2` need zero manifest changes.
- Own build-script execution inside the same DAG scheduler so `cargo::` directives are captured into action keys directly instead of bypassing the cache (`mbx explain` on `moq-relay` still bypasses `proc-macro2`, `thiserror`, and `anyhow` on `build-script-declarations-pending`).
- Reuse `mbx`'s remote cache protocol or store format where practical so CI and agent hosts share warm artifacts without maintaining two caches.
- Verify bit-for-bit test parity on `moq-relay` and record cold/warm retired instructions in [the build-speed benchmark](/bench/build/README.md).
