# [M] Fit the MoQ Go module under the 450 MiB unpacked size budget

## Goal

Measure per-target MoQ Go archive sizes and update Go module packaging so the two-variant MoQ stand-in stays below the 450 MiB nightly threshold and 500 MiB Go module limit while preserving platform coverage, byte-for-byte reproducibility, binding import paths, and normal GOPROXY and vendored Go installation.

Non-goals: raising the 450 MiB nightly threshold or Go's 500 MiB `GO_ZIP_MAX` limit, dropping required Go targets, or loosening LTO before measuring per-target archive contents.

## Plan

Decided 2026-12-18 (maintainer, `/quest-import`): ✅ Plan measure-first, split-if-needed — measure per-target archive sizes against [PR #1904](https://github.com/kixel-ai/rust2/pull/1904)'s ~418 MB control first; if agreed compaction cannot stay safely under the 450 MiB nightly cap with required ABI symbols intact, split into per-target Go archive sub-modules with bidirectional version pinning (matching [moq-dev/moq#12327](https://github.com/moq-dev/moq/pull/12327#issuecomment-7829058218) / [kixel-ai/rust2#1292](https://github.com/kixel-ai/rust2/issues/1292)), and verify with the MoQ matrix and fresh-cache GOPROXY/vendored Go consumers under existing limits (rejected: skipping single-module measurement/compaction to split immediately).

- **Measure first:** break down per-target `.a` archive sizes and section/symbol contributors in the 609 MB two-variant MoQ stand-in (`moq@v0.0.0` in `ffi/release/package.py`'s `go_modules`) and compare scope and private-symbol compaction directly against [PR #1904](https://github.com/kixel-ai/rust2/pull/1904)'s ~418 MB eight-target single-module control and [PR #1966](https://github.com/kixel-ai/rust2/pull/1966)'s packaging revision.
- **Compact or split:**
  - If agreed private-symbol compaction (keeping all required ABI symbols intact and coordinating with [Go core concrete Ref/RefMut](/quest/m1/ffi-native-surfaces/go.md) / [PR #2010](https://github.com/kixel-ai/rust2/pull/2010)'s edits to Go archive symbol isolation/compaction in `ffi/release/package.py`) keeps the single module safely below the 450 MiB nightly budget, ship that compaction.
  - Otherwise, split into per-target Go archive sub-modules using the existing designs in [PR #1154](https://github.com/kixel-ai/rust2/pull/1154) and [moq-dev/moq#12327](https://github.com/moq-dev/moq/pull/12327#issuecomment-7829058218) with bidirectional version pinning between the binding module and each target archive sub-module, preserving existing Go import paths and enforcing byte-for-byte agreement and size checks per module.
- **Verify:** keep `consume_go`'s local-`replace` check for transcript parity, add fresh-cache `GOPROXY` and `go mod vendor` Go consumer checks on the MoQ matrix (plus upgrade and rollback version-pairing tests per [#1292](https://github.com/kixel-ai/rust2/issues/1292) if split), and confirm all five Go consumers pass under existing limits.

## Related

- [Measure and trim fat-LTO build time in the binding package matrix](/quest/m1/ffi-release-lto-time.md) - [PR #1966](https://github.com/kixel-ai/rust2/pull/1966) waits on this quest to complete two-variant Go consumer timings
- [Go core concrete Ref/RefMut](/quest/m1/ffi-native-surfaces/go.md) - [PR #2010](https://github.com/kixel-ai/rust2/pull/2010) also edits `ffi/release/package.py` Go archive symbol isolation and compaction

## Closes

- [#2020](https://github.com/kixel-ai/rust2/issues/2020)
