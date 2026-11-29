# [S] Report every binding package's size in CI

## Goal

Every `bindings.yml` run reports the size of every built binding package and each target's native library (raw and compressed/deflated bytes) in the workflow summary and checks registry size caps where one applies (Go 500 MiB, JSR 20 MiB, React Native npm tarball, and Maven JAR+AAR total), and `nightly.yml`'s binding benchmark reports the native `.node` addon's size as well.

## Plan

Today only `go` writes a size table to `GITHUB_STEP_SUMMARY` and checks its 500 MiB limit (`jsr` checks its 20 MiB limit, and `swift` prints one byte count to stderr). Maven, React Native (201 MB on nightly `46160797506`, right against npm's ~200 MB limit), Python wheels, Dart libraries, C archives, web tarballs, and the native Node addon (built by `nightly.yml`'s binding benchmark rather than `bindings.yml`, which tests the WebAssembly package under Node) have no summary table, so size regressions go unseen until a registry rejects an upload.

Decided 2026-11-28 (maintainer, `/quest-plan` in rust2): ✅ include a CI size summary for all binding packages alongside XZ desktop JVM natives (rejected: omit size reporting or skip XZ).

- Emit a consistent markdown table from `ffi/release/package.py` (or a small summary step in `.github/workflows/bindings.yml`) listing each package artifact's total size and each bundled library's raw and compressed size: Maven JAR + AAR (and their sum), Python wheels + sdist, Swift XCFramework, React Native npm tarball, Dart libraries, Go module, C archives, and web npm/JSR packages.
- Report the native `.node` addon's size (raw and deflated) from the binding benchmark run (`.github/workflows/nightly.yml:609-612`, `ffi/justfile:875-878`), since `bindings.yml` does not build a Node-API package today.
- Add an explicit size check for React Native against npm's tarball ceiling (matching Go's and JSR's existing checks) and report Maven's combined JAR+AAR total so `moq`'s monthly Central budget is visible on every run.
- Keep it read-only and zero-cost to build time (stat the files `package.py` and the bench build already produce).
