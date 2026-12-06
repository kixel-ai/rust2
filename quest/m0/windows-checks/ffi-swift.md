# [S] rust2-ffi's Swift fixtures run on Windows or refuse there

## Goal

On Windows, the default run's Swift fixtures (`api_swift`, `api_swift_protocol`, `std_swift_unsafe_bridge`, `two_exports_share_std_swift`, `shapes::gate::swift`, and `corpus::runtime_names`, which stops at the `swift-collections` checkout its shared `swift-libs` build runs) either pass on a Swift toolchain pinned in `mise.windows.toml`, or are a declared refusal in `sh/dispatch.sh` that names what breaks. Either way the result is measured, not assumed.

## Plan

- swift.org ships a Windows toolchain, which needs the Visual Studio Build Tools and Windows SDK the host already has, and mise has a core `swift` tool. Try the version the flake pins. If it installs and builds the fixture, fix what's left at its root, as for the other languages.
- If no pinned Windows toolchain at the flake's version works, such as a missing release or a Foundation the fixture needs that doesn't exist, refuse them on Windows with that reason. Declare each test as `needs test_ffi:<test> swiftc` beside `test_ffi` in `sh/dispatch.sh`, which both `just ci` and a direct `just ffi test` read. `corpus::runtime_names` checks every language's runtime names, so it needs the Swift part split out before a refusal, or the refusal would drop the rest. Then file a follow-up issue only if Swift on Windows becomes a consumer need.

## Hosts

- windows - the Windows Swift toolchain.
