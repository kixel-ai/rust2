# [S] Publish kla to crates.io

## Goal

Register the `kla` workflow as a crates.io Trusted Publisher so subsequent versions publish automatically.

Non-goal: moving `kla` into its own repository.

## Waiting

- Maintainer (action): Once `kla` 0.1.0 is on crates.io, sign in to crates.io in Chrome as a crate owner and open [kla Settings](https://crates.io/crates/kla/settings). Under Trusted Publishing, choose **Add** and select **GitHub**. Enter repository owner `kixel-ai`, repository name `rust2`, workflow filename `kla.yml`, and environment `release`. Click **Add** and verify that the saved GitHub publisher lists those values under Trusted Publishing. The form checks the default branch for the workflow and may show a warning while the workflow is in the draft PR.

## Closes

- [#1195](https://github.com/kixel-ai/rust2/issues/1195)

## Related

- [Publish rust2-std to crates.io once per ABI number](/quest/m1/ffi-rs/std-publish.md) - establishes the repo's initial-token plus Trusted Publishing workflow pattern
