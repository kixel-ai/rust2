# [S] rust2-ffi's Swift fixtures run on Windows or refuse there

## Goal

On Windows, `api_swift` and `api_swift_protocol` either pass on a Swift toolchain pinned in the [mise config](/quest/m0/windows-checks/tools.md), or are a declared refusal through [dispatch](/quest/m0/windows-checks/dispatch.md) that names what breaks. Either way the result is measured, not assumed.

## Plan

- swift.org ships a Windows toolchain, which needs the Visual Studio Build Tools and Windows SDK the host already has, and mise has a core `swift` tool. Try the version the flake pins. If it installs and builds the fixture, fix what's left at its root, as for the other languages.
- If no pinned Windows toolchain at the flake's version works, such as a missing release or a Foundation the fixture needs that doesn't exist, refuse the Swift lanes on Windows with that reason. Then file a follow-up issue only if Swift on Windows becomes a consumer need.

## Hosts

- windows - the Windows Swift toolchain.

## Required

- [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) - a failed shared build must fail its waiters instead of hanging the run
