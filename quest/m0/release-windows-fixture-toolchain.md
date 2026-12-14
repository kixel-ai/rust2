# [S] Keep Windows release tests off synthetic rustup pins

## Goal

Run `nightly_bump_skips_api_checks_of_breaking_crates` in [the release planner tests](/release/tests/plan.rs) on Windows with only the repository's pinned toolchains installed, without fetching or installing either fixture nightly.

## Plan

[The release recipe port](https://github.com/kixel-ai/rust2/pull/1824) saw the Windows test run rustup for `nightly-2026-01-01` while documenting the published baseline. A download rename failed before the expected compile error. The fixture's `fixture_path` prepends Cargo's directory, yet the rustc probe still reached rustup through the wrapper.

Trace Cargo, rustc and rustdoc selection through the mise and mbx environment. Keep the test's real toolchain ahead of the proxies for both synthetic pins. Verify with those channels unavailable, retaining the assertions that distinguish an unchanged pin, a stable pin and a nightly bump.

## Hosts

- windows
