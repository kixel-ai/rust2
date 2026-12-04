# [S] Pin a Go binding's native archives to its own release

## Goal

A Go consumer who downgrades a binding with `go get binding@older` builds against that
release's native archives, never newer ones kept by minimum version selection.

## Plan

`ffi/release/package.py` publishes each native archive module (`internal/<platform>`) at
the binding's version. Go treats requirements as minimums, so after `go mod tidy` a
downgrade keeps the newer archives as indirect requirements. When the C header didn't
change, the program silently links the newer Rust. No consumer serves a Go proxy yet
(`ffi/release/README.md`), so the layout can change with no migration.
Found by a re-review of [#1154](https://github.com/kixel-ai/rust2/pull/1154).

Decided with the maintainer on 2026-12-04, in /quest-import:

- ✅ Put the release in each archive module's path, so a binding release requires exactly
  its own archives. Keep the binding's import path stable and the per-platform split
  [#1154](https://github.com/kixel-ai/rust2/pull/1154) chose (rejected: an init-time version
  check in `rt`, which fails loudly but still breaks the rollback).

Verify with two releases that have the same header and different behavior: install the
newer, tidy, downgrade only the binding, and confirm module selection and the run both use
the older archive. Keep the multi-platform packaging check.

## Closes

- [#1292](https://github.com/kixel-ai/rust2/issues/1292)

## Related

- [Go std package](/quest/m1/ffi-rs/std-packages/go.md) - also changes Go module publishing
