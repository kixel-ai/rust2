# [S] Refuse a change to @rust2/ts-flate under a version release holds

## Goal

`just ci` fails when a change to `nightly/ts/flate` (its manifest, lockfile, or source) keeps
the version `origin/release` holds, as it does for `rust2-std`, so `std.yml` never skips
publishing a changed `@rust2/ts-flate` because npm already holds its version.

## Plan

[PR #1764](https://github.com/kixel-ai/rust2/pull/1764) has `std.yml` publish
`@rust2/ts-flate` at `nightly/ts/flate`'s version and skip a version npm holds. Run
`sh/frozen.py "$release" nightly/ts/flate` beside `ffi/std` in `sh/dispatch.sh`'s
`test_package_std`, and claim `nightly/ts/flate/` in the `package` module's scope, re-derived
with `sh/coverage.py package`. Its lockfile counts too, since it pins the zlib-rs the module
runs, which `sh/frozen.py` leaves out of a crate's files today.
