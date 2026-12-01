# [S] Drop x86_64 macOS from CI and the published packages

## Goal

No rust2 workflow runs on an Intel Mac (`macos-15-intel`, `macos-13`) or builds, stages, or
ships `x86_64-apple-darwin`, in CI, the release checks, or any binding package.

## Plan

Decided by the maintainer on 2026-12-01 (cross-repo CI plan,
[kixel-ai/quest#1154](https://github.com/kixel-ai/quest/pull/1154)): ✅ drop x86_64 macOS
(`macos-15-intel`, `macos-13`, `x86_64-apple-darwin`) from CI, release checks, and release
artifacts (rejected: keeping Intel Macs as a supported platform).

User-visible platform drop, for the release notes of the next binding packages (moq's
included) built through `bindings.yml`:

- The Go module no longer ships a `darwin_amd64` library, so it has nothing to link on an Intel Mac.
- The Dart package no longer ships a macOS x64 library (it shipped at macOS 10.15).
- The Python sdist no longer builds on an Intel Mac. No macOS x64 wheel shipped before, and
  the Swift package had no x86_64 slice, so neither changes.

Where it lives today:

- `.github/workflows/bindings.yml`: the `darwin-x64` (`macos-15-intel`) legs of the builds,
  the sdist, and the Go and Dart consumers, and `x86_64-apple-darwin` in the `apple` host's
  staged targets. In the 2026-11-30 Nightly these legs took 114 job-minutes, and the moq
  stand-in's build alone 58.
- `ffi/release/package.py`: `SDIST_TARGETS`, `GO_TARGETS`, `DART_TARGETS`, and
  `APPLE_LINKS`; its tests in `ffi/release/test_package.py`; and the platform lists in
  `ffi/release/README.md`.
- `.github/workflows/nightly.yml`: `x86_64-apple-darwin` in "Stage moq's API (Apple)".
- `ffi/src/go.rs` maps the target to Go's `darwin`/`amd64`; that is the exporter's target
  table, not CI, so it stays for a consumer exporting for it locally.

`x86_64-apple-ios`, the iOS simulator on Intel Macs, is not part of this drop: it stays in
"Stage moq's API (Apple)" while moq ships a binding to it.

Validate: `grep -rn 'macos-15-intel\|macos-13\|x86_64-apple-darwin\|darwin_amd64\|darwin-x64' .github ffi/release`
finds nothing, `python3 -m unittest` in `ffi/release` passes, and the binding packages'
facts list no Intel Mac library.
