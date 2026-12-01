# [S] Compile the Kotlin api test against a 32-bit Android export

## Goal

Nightly's "Export to Kotlin on Android" passes its API 24 32-bit step: the shared Kotlin
api test compiles and runs against a binding exported for `i686-linux-android`.

## Plan

Failing since 2026-11-24, every run
([job 142115467065](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115467065)):

```
tests/api.kt:1057:8: error: unresolved reference 'WORD'.
check(WORD == ULong.MAX_VALUE, "a 64-bit host has WORD")
```

[#993](https://github.com/kixel-ai/rust2/pull/993) made a constant only some targets have
exist only there, gated the api fixture's `WORD` on `target_pointer_width = "64"`, and added
that check to `ffi/tests/api.kt`. `api_android` exports for the device's target and wasm32
alone, so on the x86 emulator neither target has `WORD` and the binding rightly lacks it; a
static reference in the one Kotlin test file every export compiles cannot build there. The
exporter's behavior is #993's decided rule, so the fix is in the test: keep the 64-bit check
where the export has `WORD` and compile without it where it does not, without weakening what
the 64-bit runs check.

Reproduce with `nix develop .#android --command just ffi android` against an x86 API 24
emulator (KVM, as the job runs it), or by compiling `api.kt` against an `i686-linux-android`
export if that reaches the same `kotlinc` error.

Culprit: [#993](https://github.com/kixel-ai/rust2/pull/993) - added a static `WORD` check to the Kotlin test every export compiles, including 32-bit ones (found by check).
