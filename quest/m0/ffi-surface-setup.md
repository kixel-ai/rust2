# [S] Export the api fixture for surface checks without building its consumers

## Goal

Running `api_surface` alone on x86_64 Linux should read the generated declarations without building the Python extension, native glue, or transcript programs. In [PR 1723](https://github.com/kixel-ai/rust2/pull/1723), nextest reported the standalone test as SLOW at 71.676 seconds during `just ffi surface`. The Linux branch of `api_surface` calls `api()` for its output directory, which also builds the consumers.

## Plan

- Share the export step in [fixtures.rs](/ffi/tests/fixtures.rs) between `api_surface` and `api()`, retaining one export when the whole suite runs and the existing explicit Linux target on other hosts.
- Measure standalone and full-suite setup before and after. Check that an isolated surface run builds no consumers, detects a changed declaration, and produces the same snapshots.
