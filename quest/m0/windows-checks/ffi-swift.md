# [S] rust2-ffi's Swift fixtures run on Windows or refuse there

## Goal

On Windows, the default run's Swift fixtures (`api_swift`, `api_swift_protocol`, `std_swift_unsafe_bridge`, `two_exports_share_std_swift`, and `shapes::gate`'s Swift case) either pass on a Swift toolchain pinned in `mise.windows.toml`, or are a declared refusal in `sh/dispatch.sh` that names what breaks. Either way the result is measured, not assumed.

## Plan

- swift.org ships a Windows toolchain, which needs the Visual Studio Build Tools and Windows SDK the host already has, and mise has a core `swift` tool. Try the version the flake pins. If it installs and builds the fixture, fix what's left at its root, as for the other languages.
- If no pinned Windows toolchain at the flake's version works, such as a missing release or a Foundation the fixture needs that doesn't exist, refuse all five on Windows with that reason. Declare each test as `needs test_ffi:<test> swiftc` beside `test_ffi` in `sh/dispatch.sh`, which both `just ci` and a direct `just ffi test` read, as `api_surface` is. That leaves out whole nextest tests, so `shapes::gate`'s Swift case must become a test of its own first, or the declaration would drop every language's shapes gate. Then file a follow-up issue only if Swift on Windows becomes a consumer need.

## Hosts

- windows - the Windows Swift toolchain.

## Required

- [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) - a failed shared build must fail its waiters instead of hanging the run
