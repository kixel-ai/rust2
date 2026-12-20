# [M] Fit the MoQ Go module under the 450 MiB unpacked size budget

## Goal

Measure per-target MoQ Go archive sizes and update Go module packaging so the two-variant MoQ stand-in stays below the 450 MiB nightly threshold and 500 MiB Go module limit while preserving platform coverage, byte-for-byte reproducibility, binding import paths, and normal GOPROXY and vendored Go installation.

Non-goals: raising the 450 MiB nightly threshold or Go's 500 MiB `GO_ZIP_MAX` limit, dropping required Go targets, or loosening LTO before measuring per-target archive contents.

## Plan

Decided 2026-12-18 (maintainer, `/quest-import`): ✅ Plan measure-first, split-if-needed — measure per-target archive sizes against [PR #1904](https://github.com/kixel-ai/rust2/pull/1904)'s ~418 MB control first; if agreed compaction cannot stay safely under the 450 MiB nightly cap with required ABI symbols intact, split into per-target Go archive sub-modules with bidirectional version pinning, and verify with the MoQ matrix and fresh-cache GOPROXY/vendored Go consumers under existing limits (rejected: skipping single-module measurement/compaction to split immediately).

The [pre-split archive measurements](../../bench/ffi/multi-package.md#two-variant-go-archives) show that the compacted archives alone exceeded the nightly budget. The release builder now checks both packed and unpacked sizes for each module separately. Removing the Go-only rename pass can increase aggregate vendor size. The shared isolation pass still protects the C ABI.

- Emit one binding module and eight archive sub-modules at `<base>/internal/<platform>` with `/vN` re-appended for major versions 2 and above. Pin every archive from the binding module at the same version and preserve Go `internal` visibility and `check_major` validation.
- Remove the second private-symbol compaction pass from `go_library`, retaining debug and LLVM bitcode stripping and Windows import-name normalization.
- Use a dotted MoQ module path in the workflow, rewrite the stand-in's bare imports only in generated consumer checks, and stage the unreleased `STD_GO` module in the local proxy for fresh-cache GOPROXY and vendored builds.
- Verify per-target archives, proxy installation, `go mod vendor`, downgrade behavior, SIV paths, and byte-for-byte rebuilds including Go proxy files.

Remaining verification on the next two-variant MoQ matrix run is to record all nine module sizes without compaction and confirm all five Go consumers match native output from the proxy and vendor tree.

## Related

- [Measure and trim fat-LTO build time in the binding package matrix](/quest/m1/ffi-release-lto-time.md) - [PR #1966](https://github.com/kixel-ai/rust2/pull/1966) waits on this quest to complete two-variant Go consumer timings

## Closes

- [#2020](https://github.com/kixel-ai/rust2/issues/2020)
