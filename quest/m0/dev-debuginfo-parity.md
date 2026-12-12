# [S] CI and developer hosts build dev and test profiles with the same debuginfo

## Goal

A dev or test build on a hosted runner carries the same debuginfo as one on a maintainer's host, so a speed or size measured on one holds on the other, and the runners stop compiling, linking, and hashing debuginfo nobody reads there. Non-goals: release profiles, and jobs that read debuginfo on purpose (Valgrind's and Miri's reports, sanitizers' stacks), which keep it.

## Plan

Found in [#1640](https://github.com/kixel-ai/rust2/pull/1640): maintainer hosts build `[unoptimized]` (the dotfiles' `~/.cargo/config.toml` sets `[profile.dev] debug = false`), while every hosted job builds `[unoptimized + debuginfo]`, Cargo's default. The gap hid [#1615](https://github.com/kixel-ai/rust2/pull/1615)'s regression: measured locally, the step digests cost little; with CI's debuginfo, the exporter grows from 54 MB to 265 MB, the api fixture's `libapi.a` to 173 MB, and each C++ test program to 75 MB, and a replayed `api_cpp` spent 16.5 CPU seconds rather than 4.9.

Set the dev profile's `debug` in the repository, in the root and `nightly/` workspace manifests, so every host builds alike, and give back debuginfo where a job reads it (an environment override in that job). Measure `just ci` CPU on a hosted runner before and after.

## Waiting

- Maintainer: which debuginfo should rust2's dev and test builds carry, on every host alike?
  - `debug = false` in both workspace manifests (Recommended) - what maintainer hosts already build, so measurements carry over; panics keep file:line, backtraces lose line numbers; jobs that read debuginfo set it back
  - `debug = "line-tables-only"` in both workspace manifests - backtraces keep file:line at a fraction of full debuginfo's size, but every host's builds change, maintainers' included
  - Leave Cargo's default on CI - keeps full debuginfo for a hosted failure's backtrace, and leaves the gap between measurements here and on CI
