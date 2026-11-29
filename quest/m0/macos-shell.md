# [S] Build the dev shell on macOS again

## Goal

`nix develop` builds on aarch64-darwin, so every macOS check (`just ci`, `just ffi test
swift`, `just ffi moq-swift`) runs on a Mac such as mini again.

## Plan

On 2026-11-29 on mini, the default shell failed while building nixpkgs'
`swift-collections-1.7.6`. Its `install_name_tool` step stopped on
`libInternalCollectionsUtilities.dylib`: "larger updated load commands do not fit (the
program must be relinked, and you may need to use -headerpad or
-headerpad_max_install_names)". swift, indexstore-db and the shell all depend on it.
The flake's `nixpkgs` follows kixel-ai/quest's pin.

- Reproduce on mini at main's `flake.lock`, and check whether a newer nixpkgs already
  fixes the derivation.
- Recommended: override `swift-collections` in `flake.nix` to link with
  `-Wl,-headerpad_max_install_names`, the fix the error names. It is scoped to darwin and
  can be dropped once nixpkgs carries the fix. Report it upstream to nixpkgs with the log.
- Rejected: marking swiftc broken on darwin, so that `flake.nix`'s
  `swiftc.meta.broken` check leaves Swift out of the shell. The Swift binding's checks
  would then have no compiler on the one platform whose Swift users matter most.
- Verify by running `nix develop --command just ffi test swift` on mini.

## Hosts

- macos - the failure is in the aarch64-darwin dev shell
