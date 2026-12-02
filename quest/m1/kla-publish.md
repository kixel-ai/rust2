# [S] Publish kla to crates.io

## Goal

`kla` is published to crates.io at `0.1.0` with a crates.io Trusted Publishing workflow for subsequent releases so `moq` can depend on it directly.

Non-goal: moving `kla` into its own repository.

## Plan

`kla` joined `rust2` on 2026-11-30 (`kla/Cargo.toml`: `0.1.0`, zero external dependencies, standalone `[workspace]`), and `moq-dev/moq` (`quest/m4/formal-invariants/kla.md`) is waiting on a crates.io release.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Wait for [kla transition event and outputs](/quest/m1/kla-transition-output.md) before publishing `0.1.0` so `moq` adopts the clean API with no immediate `0.1` to `0.2` break (rejected: publishing `0.1.0` first and breaking in `0.2.0`).

Mirror [publish rust2-std](https://github.com/kixel-ai/rust2/pull/1145)'s publishing pattern:

- Verify `cargo package --list` in `kla/` includes the license files (`kla/` is its own `[workspace]` while `LICENSE-*` files sit at the repo root; copy or include them cleanly if `cargo package` omits them) and confirm `kla/README.md` renders cleanly on crates.io.
- Publish the initial `0.1.0` release using Bitwarden Secrets Manager's `cargo-ci-credential` (`publish-new` scope), since crates.io enables Trusted Publishing only after the first publish.
- Add a GitHub Actions workflow (`.github/workflows/kla.yml`) that publishes new `kla` versions via crates.io Trusted Publishing when `kla/Cargo.toml`'s version bumps, and register it on crates.io (crate Settings, Trusted Publishing) by driving Chrome so future releases need no token.

## Required

- [Check the event and outputs of a kla model transition](/quest/m1/kla-transition-output.md) - lands the breaking transition API before `0.1.0` publishes

## Closes

- [#1195](https://github.com/kixel-ai/rust2/issues/1195)

## Related

- [Publish rust2-std to crates.io once per ABI number](https://github.com/kixel-ai/rust2/pull/1145) - establishes the repo's initial-token plus Trusted Publishing workflow pattern
