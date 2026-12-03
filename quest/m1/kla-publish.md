# [S] Publish kla to crates.io

## Goal

Publish `kla` 0.1.0 to crates.io so `moq` can depend on it, and register the workflow as a Trusted Publisher for subsequent releases.

Non-goal: moving `kla` into its own repository.

## Plan

- Bootstrap `kla` at `0.1.0` with the transition event and output API the maintainer selected on 2026-12-01. Check that `cargo package --list` includes both licenses. After the package checks and local PR review pass, publish that version with Bitwarden Secrets Manager's `cargo-ci-credential` (`publish-new` scope). Confirm `cargo info kla@0.1.0` resolves and crates.io renders the packaged README.
- Register `.github/workflows/kla.yml` for future versions after the bootstrap. The workflow checks the index before exchanging its GitHub identity for a publish token.

## Waiting

- Maintainer (action): Once `kla` 0.1.0 is on crates.io, sign in to crates.io in Chrome as a crate owner and open [kla Settings](https://crates.io/crates/kla/settings). Under Trusted Publishing, choose **Add** and select **GitHub**. Enter repository owner `kixel-ai`, repository name `rust2`, workflow filename `kla.yml`, and environment `release`. Click **Add** and verify that the saved GitHub publisher lists those values under Trusted Publishing. The form checks the default branch for the workflow and may show a warning while the workflow is in the draft PR.

## Closes

- [#1195](https://github.com/kixel-ai/rust2/issues/1195)

## Related

- [Publish rust2-std to crates.io once per ABI number](https://github.com/kixel-ai/rust2/pull/1145) - establishes the repo's initial-token plus Trusted Publishing workflow pattern
