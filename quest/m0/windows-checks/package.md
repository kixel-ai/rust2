# [S] The package module's tests pass on Windows

## Goal

Both package lanes, `test_package` and `test_package_std`, and its check pass on Windows under the [pinned tools](/quest/m0/windows-checks/tools.md), running every case they run on Linux.

## Plan

- Measured on 2026-12-05: 13 of 157 `ffi/release/test_package.py` cases errored. Eleven need `deno` (the web compatibility probes in `std_web_compatible`) or `go` (`Go.test_module_path_as_go_reads_it`, `test_module_as_a_proxy_serves_it`). The pinned tools give them both. Re-run once tools land, and fix what remains at its root.
- A Swift case expects `/` in paths. Have the code under test emit the form the package format requires, which is `/` inside an archive or manifest, rather than loosening the assertion. If the test compares a host path, build the expectation with `pathlib`.
- `test_the_csharp_package_is_the_assembly_for_each_framework` needs `dotnet`.
- `test_a_downgrade_links_its_own_releases_archive` skips Windows even with Go, a C compiler and `ar` present, so release-archive linkage goes unchecked there. Run it on Windows with the MinGW setup that [ffi-managed](/quest/m0/windows-checks/ffi-managed.md) uses for Go.
- `ffi/release/std.py` passed on Windows. Its earlier "0.1.4 is older than 0.1.5" failure came from a stale checkout.

## Hosts

- windows - the failures exist only there.

## Required

- [tools](/quest/m0/windows-checks/tools.md) - deno, go and dotnet
