# [S] Run the driver tests on Windows in the nightly

## Goal

The nightly runs `just driver test` natively on Windows (MSVC), so a Windows-only
regression in `driver/pub` or `driver/lean` shows up there. Nothing a pull request or the
queue waits on runs it.

## Plan

`rust2-pub`'s audit fixture failed only on native Windows
([#1241](https://github.com/kixel-ai/rust2/issues/1241)), and nothing caught it: the
nightly's `driver` module runs on Linux only, and its Windows jobs stage moq's API and run
the FFI checks.

Add a separate nightly job on a hosted Windows runner, with the driver's pinned toolchain
and the usual nextest bounds, independent of FFI staging. Confirm, by dispatching it on the
branch, that the pub audit fixture and Lean's refusal-census fixture actually run. The
`report` job runs only on scheduled events, so check that the new job is listed in its
`needs` rather than expecting a dispatch to reach the nightly issue.

## Closes

- [#1271](https://github.com/kixel-ai/rust2/issues/1271)

## Related

- [cross-platform-spike](/quest/m2/ts-release/cross-platform-spike.md) - links this as related work
