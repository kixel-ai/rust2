# [M] Maven std package

## Goal

The `ai.kixel:rust2-std` Maven package holds `ffi/runtime/std.kt`, `types.kt`, and `FastNative.kt` only in raw-source builds, as package `rust2.std`. Two families' bindings in one app share its classes, and D8 sees one `FastNative`.

## Plan

- Follow the [epic](/quest/m1/ffi-rs/std-packages/README.md): the package holds only what is the same in every export, frees through the value's owner, and follows the epic's `0.<ABI>` + independent patch versioning and dependency-floor rules.
- The family's generated binding imports it instead of writing the runtime under its prefix, and `ffi/release/package.py` publishes it per the epic.

Decided 2026-12-04 (maintainer, [kixel-ai/rust2#1313](https://github.com/kixel-ai/rust2/pull/1313#issuecomment-7406311034)):

- ✅ The package holds shared value types only (`types.kt`, `Bytes`, `Waker`, `Mut`, `Unsigned`, `FastNative`) in Kotlin package `rust2.std`, published as Maven artifact `rust2-std` under a Kixel-owned groupId, with its natives registered per export through `RegisterNatives` while encoding, handles, and the loader stay in each export (rejected: `rt.kt` and `types.kt` both; a top-level `std` package; a separate std native library).

## Waiting

- Maintainer (action): verify the `ai.kixel` namespace on the Maven Central Portal (central.sonatype.com, DNS TXT record on `kixel.ai`), then add `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD` (a Portal user token), `SIGNING_KEY`, and `SIGNING_PASSWORD` (an armored GPG key published to a keyserver) to the `release` environment; `gh api repos/kixel-ai/rust2/environments/release/secrets --jq '.secrets[].name'` lists them. Until then `std.yml`'s `kotlin` job and a tagged Kotlin export build's `std --central-published` check fail.
