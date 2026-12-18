# [L] Shorten cold FFI fixture runs on Linux and macOS

## Goal

Fresh worktrees complete the full FFI lane without redundant export waits or consumer builds. Measure Linux and macOS independently and preserve all differential cases, isolation and deadlines.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Combine the two reports because they share host exports and consumer setup. Require separate evidence for each platform and avoid assuming one scheduler change helps both.

Run the `ffi` and `ffi_exports` lanes together and separately from matched fresh and warm worktrees on each OS. Record nextest per-case and total time, build and lock waits, exporter and glue work, compiler cache hits, download time, and per-language compile and link CPU. Distinguish waiting for the host fixture from executing the language driver. Check the existing Linux export group, macOS priorities and [shared exporter builds](https://github.com/kixel-ai/rust2/pull/1958) before attributing contention.

Fix the measured bottleneck at its owner. Share identical immutable prerequisites once and remove duplicate consumer work or schedule conflicting exports where the timeline justifies it. Keep writable outputs independent, preserve failure propagation and check a cold invalidation. Repeat the matrix with the same inputs, report slow cases and critical path by host, and retain nextest thresholds.

## Hosts

- linux - full-lane contention and cold worktree comparison
- macos - separate first-run, Swift and concurrent export measurements

## Closes

- [#1881](https://github.com/kixel-ai/rust2/issues/1881)
- [#1892](https://github.com/kixel-ai/rust2/issues/1892)
