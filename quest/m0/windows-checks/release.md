# [S] rust2-release's tests pass on Windows

## Goal

`just release test` passes on Windows, with every test that passes on Linux compiled and run. A test whose behavior differs on Windows must assert that Windows behavior, not be configured out.

## Plan

- `release/tests/plan.rs` doesn't compile on Windows. It sets a mode with `std::os::unix::fs::PermissionsExt` (around line 202) and builds an `OsStr` with `std::os::unix::ffi::OsStrExt` (around line 1794).
  - Gate the mode on `cfg(unix)` only where Windows has no counterpart, such as the executable bit of a stub tool. A Windows stub needs a runnable form instead, such as a `.cmd` or a built binary.
  - Rewrite the non-UTF-8 path case for Windows, where an `OsStr` holds unpaired surrogates (`OsStringExt::from_wide`), so the test still covers it.
- Other agents saw 7 publish and `run` integration tests in `release/` fail on Windows on unchanged code. Find each root cause: stub tools on `PATH`, `/` in expected paths, CRLF, or what `Command` resolves. Fix it in `rust2-release` itself when its real Windows behavior is wrong, since it is to publish from any host.

## Hosts

- windows - the failures exist only there.
