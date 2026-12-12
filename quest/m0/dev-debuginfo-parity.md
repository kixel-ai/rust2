# [S] CI and developer hosts build dev and test profiles with the same debuginfo

## Goal

A dev or test build on a hosted runner carries the same debuginfo as one on a maintainer's host, so a speed or size measured on one holds on the other, and the runners stop compiling, linking, and hashing debuginfo nobody reads there. Non-goals: release profiles, and jobs that read debuginfo on purpose (Valgrind's and Miri's reports, sanitizers' stacks), which keep it.

## Plan

Found in [#1640](https://github.com/kixel-ai/rust2/pull/1640): maintainer hosts build `[unoptimized]` (the dotfiles' `~/.cargo/config.toml` sets `[profile.dev] debug = false`), while every hosted job builds `[unoptimized + debuginfo]`, Cargo's default. The gap hid [#1615](https://github.com/kixel-ai/rust2/pull/1615)'s regression: measured locally, the step digests cost little; with CI's debuginfo, the exporter grows from 54 MB to 265 MB, the api fixture's `libapi.a` to 173 MB, and each C++ test program to 75 MB, and a replayed `api_cpp` with `rust2-step` unoptimized spent 16.5 CPU seconds with debuginfo rather than 4.9 without. Once the digests ran optimized, a hosted probe of `Dispatch coverage (ffi)` with `CARGO_PROFILE_DEV_DEBUG=false` ([run 48970964705](https://github.com/kixel-ai/rust2/actions/runs/48970964705)) built the tests in 1m 10s rather than 2m 34s, but its fixture tests took as long as with debuginfo (`api_cpp` 443 and 459 s against 406 and 457 s), so the gain is build time and measurements that carry over, not test time.

Decided 2026-12-12 (maintainer): `debug = false` for CI and hosts alike (rejected: `line-tables-only`, and leaving Cargo's default on CI).

Set it where every build reads it: `CARGO_PROFILE_DEV_DEBUG=false`, exported by the flake's dev shell (and `mise.windows.toml` on Windows). A workspace manifest would miss the fixtures, the generated glue, and the corpus, each built as a workspace of its own (the glue's profiles copy `ffi/fixtures`'), and a developer's `~/.cargo/config.toml` overrides a manifest's profile, while the environment overrides both. A job that reads debuginfo sets the variable back, and jobs that skip the dev shell (the MSVC and Apple Clang `cpp` lanes, the Windows driver tests) set it in their workflow `env:`. Measure `Dispatch coverage (ffi)` and `just ci` on hosted runners before and after.
