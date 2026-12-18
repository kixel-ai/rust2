# [M] Honor Cargo environment precedence in the libtest probe

## Goal

Vango uses stock libtest whenever the workspace effectively disables bootstrap, including when a previously compiled adapter is available.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Share effective Cargo environment resolution across package actions and the probe. Check toolchain unstable-feature selection against the same rules.

[The adapter](https://github.com/kixel-ai/rust2/pull/1919) reads only the inherited `RUSTC_BOOTSTRAP` in `harness/bridge.rs`. Factor the `[env]` precedence in `rustc::package_env` so a forced value wins, a non-forced value fills an absent variable, and otherwise inheritance wins. Decide before opening or reusing an adapter. Keep the adapter opt-in scoped to its own crate. Trace `toolchain.rs` flag selection and apply the same effective value wherever the compiled command sees it, respecting crate-specific bootstrap lists.

Compare with Cargo for unset, inherited, forced and non-forced overrides, including `-1` against `1` in both directions. Warm the adapter first, change configuration without cleaning and verify stock execution, then re-enable. Confirm package code receives no adapter-only privilege and the chosen flags match the effective compiler.

## Closes

- [#1930](https://github.com/kixel-ai/rust2/issues/1930)
