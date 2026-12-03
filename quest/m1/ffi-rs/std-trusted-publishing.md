# [XS] Require trusted publishing for all new rust2-std versions

## Goal

Enable crates.io's "Require trusted publishing for all new versions" setting on `rust2-std` and verify it on the crate's settings page, so future publishes can only come from the configured main-only GitHub Actions release workflow, without republishing `0.1.0` or changing workflow code.

## Plan

Follow-up requested in [#1145](https://github.com/kixel-ai/rust2/pull/1145#issuecomment-7353674931). Once [#1145](https://github.com/kixel-ai/rust2/pull/1145) merges, confirm the configured repository, workflow file, and environment match `rust2-std`'s main-only release workflow, then enable "Require trusted publishing for all new versions" on crates.io's crate Settings page and verify the setting is active. That disables token-based publishing; do not publish a throwaway version to test it.

Decided 2026-12-02 (maintainer, /quest-import):

- ✅ Agent drives Chrome after [#1145](https://github.com/kixel-ai/rust2/pull/1145) lands, matching its 2026-11-30 decision to configure trusted publishing via Chrome (rejected: Maintainer action where the crate owner toggles it manually).

## Waiting

- kixel-ai/rust2: [#1145](https://github.com/kixel-ai/rust2/pull/1145) merges and confirms the main-only release workflow and trusted publisher for `rust2-std`; check that `#1145` is merged on `main`.

## Closes

- [#1251](https://github.com/kixel-ai/rust2/issues/1251)
