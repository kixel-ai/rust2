# [S] Run rust2-ffi as a rustc wrapper on macOS

## Goal

`just ci` and `just ffi moq-swift` pass on aarch64-darwin, such as mini, as they do on Linux.

## Plan

With the dev shell building again, on 2026-11-29 on mini `just ci` fails in its `ffi` and
`ffi_exports` lanes. Both abort with "dyld: Library not loaded: @rpath/librustc_driver-*.dylib"
(`no LC_RPATH's found`) when `rust2-ffi rustc -vV` runs as cargo's rustc wrapper: the
`ffi_exports` lane's `moq-write` and the `cached` fixture in `ffi/tests/fixtures.rs`. The
binary is the one in mbx's target cache. `ffi/justfile`'s `exporter` sets `DYLD_LIBRARY_PATH`
for the exporter itself, but a wrapper cargo starts goes through a shell, and macOS drops
`DYLD_*` across a SIP-protected one. `just ffi test swift` passes, so only runs through a
wrapper fail.

- Reproduce with `nix develop --command just ci` on mini.
- rust2-lean aborts the same way when the `lean` lanes (`just driver lean-kio`, `lean-moq`,
  `lean-fixture`) run `driver/target/release/rust2-lean` directly, with no `DYLD_LIBRARY_PATH`
  at all; `just ci` runs them on any `driver/lean/` diff.
- Fix at the root: link `rust2-ffi` and `rust2-lean` with an rpath to the sysroot's libraries on
  macOS, so no environment variable has to survive a shell, rather than chasing each caller.
- Then run `just ffi moq-swift` on mini, which `moq-write` blocks, the lanes `just ci`
  stopped before, and `just ci --only=lean`'s equivalent, `sh/dispatch.sh test --only=lean`.

## Hosts

- macos - the failure is in the aarch64-darwin dev shell
