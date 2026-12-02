# [XS] Require trusted publishing for all new rust2-std versions

## Goal

Enable crates.io's "Require trusted publishing for all new versions" setting on `rust2-std` and verify it on the crate's settings page, so future publishes can only come from the configured main-only GitHub Actions release workflow, without republishing `0.1.0` or changing workflow code.

## Plan

Follow-up requested in [#1145](https://github.com/kixel-ai/rust2/pull/1145#issuecomment-7353674931). Once [std-publish](/quest/m1/ffi-rs/std-publish.md) lands, confirm the configured repository, workflow file, and environment match `rust2-std`'s main-only release workflow, then enable "Require trusted publishing for all new versions" on crates.io's crate Settings page and verify the setting is active. That disables token-based publishing; do not publish a throwaway version to test it.

Decided 2026-12-02 (maintainer, /quest-import):

- ✅ Agent drives Chrome after [std-publish](/quest/m1/ffi-rs/std-publish.md) lands, matching the 2026-11-30 decision in `std-publish.md` (rejected: Maintainer action where the crate owner toggles it manually).

## Required

- [Publish rust2-std to crates.io once per ABI number](/quest/m1/ffi-rs/std-publish.md) - main-only release workflow and trusted publisher must be landed and confirmed first

## Closes

- [#1251](https://github.com/kixel-ai/rust2/issues/1251)
